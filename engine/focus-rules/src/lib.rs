use serde::{Deserialize, Serialize};

pub const POLICY_SCHEMA_VERSION: u32 = 1;

/// Monday is bit 0 and Sunday is bit 6. A set bit means the rule is active that day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    pub weekday_mask: u8,
    /// Minutes after midnight, inclusive, in the user's local timezone.
    pub start_minute: u16,
    /// Minutes after midnight, exclusive. Equal start/end is treated as all-day.
    pub end_minute: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum Target {
    AppPackage(String),
    Domain(String),
    UrlPrefix { host: String, path_prefix: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub label: Option<String>,
    pub target: Target,
    pub enabled: bool,
    pub schedule: Option<Schedule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyBundle {
    pub schema_version: u32,
    pub master_enabled: bool,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMoment {
    /// Monday = 0 .. Sunday = 6.
    pub weekday: u8,
    /// 0 .. 1439.
    pub minute_of_day: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub blocked: bool,
    pub matched_rule_ids: Vec<String>,
    pub reason: String,
}

impl Schedule {
    pub fn is_valid(&self) -> bool {
        self.weekday_mask <= 0b0111_1111
            && self.start_minute <= 1439
            && self.end_minute <= 1439
    }

    pub fn is_active_at(&self, moment: LocalMoment) -> bool {
        if moment.weekday > 6 || moment.minute_of_day > 1439 || !self.is_valid() {
            return false;
        }
        if self.start_minute == self.end_minute {
            return self.day_enabled(moment.weekday);
        }

        if self.start_minute < self.end_minute {
            return self.day_enabled(moment.weekday)
                && moment.minute_of_day >= self.start_minute
                && moment.minute_of_day < self.end_minute;
        }

        // Overnight interval: late part belongs to today's selected day;
        // early part belongs to the previous selected day.
        if moment.minute_of_day >= self.start_minute {
            return self.day_enabled(moment.weekday);
        }
        if moment.minute_of_day < self.end_minute {
            let previous_day = (moment.weekday + 6) % 7;
            return self.day_enabled(previous_day);
        }
        false
    }

    fn day_enabled(&self, weekday: u8) -> bool {
        self.weekday_mask & (1u8 << weekday) != 0
    }
}

impl Rule {
    pub fn is_active_at(&self, moment: LocalMoment) -> bool {
        self.enabled && self.schedule.map(|s| s.is_active_at(moment)).unwrap_or(true)
    }
}

/// Normalizes a domain or host string to lowercase without leading/trailing dots or `www.`.
pub fn normalize_host(input: &str) -> String {
    let trimmed = input.trim().trim_matches('.').to_ascii_lowercase();
    let without_port = trimmed.split(':').next().unwrap_or(&trimmed);
    without_port
        .strip_prefix("www.")
        .unwrap_or(without_port)
        .to_string()
}

/// Extracts `(normalized_host, path)` from a full URL or bare host/path string.
pub fn parse_url_parts(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_scheme = if let Some(idx) = trimmed.find("://") {
        &trimmed[idx + 3..]
    } else {
        trimmed
    };
    let (authority, path_and_query) = match without_scheme.find('/') {
        Some(idx) => (&without_scheme[..idx], &without_scheme[idx..]),
        None => (without_scheme, "/"),
    };
    let host_part = authority.rsplit('@').next().unwrap_or(authority);
    let host = normalize_host(host_part);
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    let path = path_and_query
        .split('?')
        .next()
        .unwrap_or("/")
        .split('#')
        .next()
        .unwrap_or("/")
        .to_string();
    let normalized_path = if path.starts_with('/') {
        path
    } else {
        format!("/{}", path)
    };
    Some((host, normalized_path))
}

/// Matches exact domain or any subdomain (e.g., `m.instagram.com` matches `instagram.com`).
pub fn host_matches(actual_host: &str, rule_host: &str) -> bool {
    let actual = normalize_host(actual_host);
    let target = normalize_host(rule_host);
    if actual.is_empty() || target.is_empty() {
        return false;
    }
    actual == target || actual.ends_with(&format!(".{}", target))
}

/// Safety list: never allow rules to lock system Settings, installer, or FOCUSFORGE itself.
pub fn is_protected_system_package(package: &str) -> bool {
    let pkg = package.trim().to_ascii_lowercase();
    matches!(
        pkg.as_str(),
        "com.android.settings"
            | "com.android.systemui"
            | "com.android.packageinstaller"
            | "com.google.android.packageinstaller"
            | "com.android.phone"
            | "com.android.dialer"
            | "com.google.android.dialer"
            | "com.android.emergency"
            | "app.focusforge.android"
    )
}

impl PolicyBundle {
    pub fn default_policy() -> Self {
        Self {
            schema_version: POLICY_SCHEMA_VERSION,
            master_enabled: true,
            rules: vec![
                Rule {
                    id: "ig-explore".into(),
                    label: Some("Instagram Explore".into()),
                    target: Target::UrlPrefix {
                        host: "instagram.com".into(),
                        path_prefix: "/explore".into(),
                    },
                    enabled: true,
                    schedule: None,
                },
                Rule {
                    id: "ig-reels".into(),
                    label: Some("Instagram Reels".into()),
                    target: Target::UrlPrefix {
                        host: "instagram.com".into(),
                        path_prefix: "/reels".into(),
                    },
                    enabled: true,
                    schedule: None,
                },
                Rule {
                    id: "ig-reel-item".into(),
                    label: Some("Instagram single Reel".into()),
                    target: Target::UrlPrefix {
                        host: "instagram.com".into(),
                        path_prefix: "/reel/".into(),
                    },
                    enabled: true,
                    schedule: None,
                },
                Rule {
                    id: "yt-shorts".into(),
                    label: Some("YouTube Shorts".into()),
                    target: Target::UrlPrefix {
                        host: "youtube.com".into(),
                        path_prefix: "/shorts".into(),
                    },
                    enabled: true,
                    schedule: None,
                },
                Rule {
                    id: "tiktok-domain".into(),
                    label: Some("TikTok".into()),
                    target: Target::Domain("tiktok.com".into()),
                    enabled: false,
                    schedule: None,
                },
                Rule {
                    id: "android-tiktok".into(),
                    label: Some("TikTok Android App".into()),
                    target: Target::AppPackage("com.zhiliaoapp.musically".into()),
                    enabled: false,
                    schedule: None,
                },
            ],
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != POLICY_SCHEMA_VERSION {
            return Err(format!(
                "Unsupported schema_version {} (expected {})",
                self.schema_version, POLICY_SCHEMA_VERSION
            ));
        }
        for rule in &self.rules {
            if rule.id.trim().is_empty() {
                return Err("Rule id cannot be empty".into());
            }
            if let Some(sched) = rule.schedule {
                if !sched.is_valid() {
                    return Err(format!("Rule '{}' has invalid schedule bounds", rule.id));
                }
            }
            match &rule.target {
                Target::AppPackage(pkg) => {
                    if is_protected_system_package(pkg) {
                        return Err(format!(
                            "Rule '{}' cannot block protected system or recovery package '{}'",
                            rule.id, pkg
                        ));
                    }
                }
                Target::Domain(domain) => {
                    if normalize_host(domain).is_empty() {
                        return Err(format!("Rule '{}' has empty domain", rule.id));
                    }
                }
                Target::UrlPrefix { host, path_prefix } => {
                    if normalize_host(host).is_empty() || !path_prefix.starts_with('/') {
                        return Err(format!(
                            "Rule '{}' must have a valid host and path_prefix starting with '/'",
                            rule.id
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn evaluate_url(&self, raw_url: &str, moment: LocalMoment) -> EvaluationResult {
        if !self.master_enabled {
            return EvaluationResult {
                blocked: false,
                matched_rule_ids: vec![],
                reason: "Master shield is disabled".into(),
            };
        }
        let Some((host, path)) = parse_url_parts(raw_url) else {
            return EvaluationResult {
                blocked: false,
                matched_rule_ids: vec![],
                reason: "Unparseable or empty URL".into(),
            };
        };

        let mut matched = Vec::new();
        for rule in &self.rules {
            if !rule.is_active_at(moment) {
                continue;
            }
            match &rule.target {
                Target::Domain(domain) if host_matches(&host, domain) => {
                    matched.push(rule.id.clone());
                }
                Target::UrlPrefix {
                    host: rule_host,
                    path_prefix,
                } if host_matches(&host, rule_host) && path.starts_with(path_prefix.as_str()) => {
                    matched.push(rule.id.clone());
                }
                _ => {}
            }
        }

        if matched.is_empty() {
            EvaluationResult {
                blocked: false,
                matched_rule_ids: matched,
                reason: format!("Allowed: {}{}", host, path),
            }
        } else {
            EvaluationResult {
                blocked: true,
                matched_rule_ids: matched.clone(),
                reason: format!("Blocked by rule(s): {}", matched.join(", ")),
            }
        }
    }

    pub fn evaluate_app_package(&self, package: &str, moment: LocalMoment) -> EvaluationResult {
        if !self.master_enabled {
            return EvaluationResult {
                blocked: false,
                matched_rule_ids: vec![],
                reason: "Master shield is disabled".into(),
            };
        }
        if is_protected_system_package(package) {
            return EvaluationResult {
                blocked: false,
                matched_rule_ids: vec![],
                reason: "Protected system or recovery app is always allowed".into(),
            };
        }
        let target_pkg = package.trim().to_ascii_lowercase();
        let matched: Vec<String> = self
            .rules
            .iter()
            .filter(|r| r.is_active_at(moment))
            .filter(|r| matches!(&r.target, Target::AppPackage(p) if p.trim().to_ascii_lowercase() == target_pkg))
            .map(|r| r.id.clone())
            .collect();

        if matched.is_empty() {
            EvaluationResult {
                blocked: false,
                matched_rule_ids: matched,
                reason: format!("Allowed app: {}", package),
            }
        } else {
            EvaluationResult {
                blocked: true,
                matched_rule_ids: matched.clone(),
                reason: format!("Blocked by rule(s): {}", matched.join(", ")),
            }
        }
    }

    /// Exports enabled domain-level rules as a clean, reversible hosts block snippet.
    /// URL-prefix rules (like Instagram /reels or YouTube /shorts) are intentionally excluded
    /// so DMs, Stories, and standard videos remain accessible via the browser extension.
    pub fn export_hosts_block(&self) -> String {
        let mut lines = vec![
            "# BEGIN FOCUSFORGE".to_string(),
            "# Generated locally by FOCUSFORGE. Remove this entire section to restore defaults.".to_string(),
        ];
        if self.master_enabled {
            let mut domains = Vec::new();
            for rule in &self.rules {
                if !rule.enabled {
                    continue;
                }
                if let Target::Domain(d) = &rule.target {
                    let norm = normalize_host(d);
                    if !norm.is_empty() && !domains.contains(&norm) {
                        domains.push(norm);
                    }
                }
            }
            for domain in domains {
                lines.push(format!("0.0.0.0 {}", domain));
                lines.push(format!("0.0.0.0 www.{}", domain));
            }
        }
        lines.push("# END FOCUSFORGE".to_string());
        lines.join("\n")
    }

    /// Exports enabled domain-level rules as dnsmasq directives.
    pub fn export_dnsmasq(&self) -> String {
        let mut lines = vec![
            "# FOCUSFORGE dnsmasq domain filter (local & reversible)".to_string(),
        ];
        if self.master_enabled {
            for rule in &self.rules {
                if !rule.enabled {
                    continue;
                }
                if let Target::Domain(d) = &rule.target {
                    let norm = normalize_host(d);
                    if !norm.is_empty() {
                        lines.push(format!("address=/{}/0.0.0.0", norm));
                    }
                }
            }
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_window_is_start_inclusive_end_exclusive() {
        let schedule = Schedule { weekday_mask: 1, start_minute: 9 * 60, end_minute: 17 * 60 };
        assert!(schedule.is_active_at(LocalMoment { weekday: 0, minute_of_day: 540 }));
        assert!(schedule.is_active_at(LocalMoment { weekday: 0, minute_of_day: 1019 }));
        assert!(!schedule.is_active_at(LocalMoment { weekday: 0, minute_of_day: 1020 }));
        assert!(!schedule.is_active_at(LocalMoment { weekday: 1, minute_of_day: 600 }));
    }

    #[test]
    fn overnight_window_uses_previous_day_for_after_midnight_part() {
        let schedule = Schedule { weekday_mask: 1, start_minute: 22 * 60, end_minute: 6 * 60 };
        assert!(schedule.is_active_at(LocalMoment { weekday: 0, minute_of_day: 23 * 60 }));
        assert!(schedule.is_active_at(LocalMoment { weekday: 1, minute_of_day: 5 * 60 }));
        assert!(!schedule.is_active_at(LocalMoment { weekday: 1, minute_of_day: 7 * 60 }));
    }

    #[test]
    fn equal_start_and_end_means_selected_day_all_day() {
        let schedule = Schedule { weekday_mask: 1 << 5, start_minute: 0, end_minute: 0 };
        assert!(schedule.is_active_at(LocalMoment { weekday: 5, minute_of_day: 1439 }));
        assert!(!schedule.is_active_at(LocalMoment { weekday: 6, minute_of_day: 120 }));
    }

    #[test]
    fn disabled_rule_never_activates() {
        let rule = Rule {
            id: "instagram".into(),
            label: None,
            target: Target::AppPackage("com.instagram.android".into()),
            enabled: false,
            schedule: None,
        };
        assert!(!rule.is_active_at(LocalMoment { weekday: 0, minute_of_day: 900 }));
    }

    #[test]
    fn instagram_dm_and_stories_stay_allowed_while_reels_and_explore_block() {
        let policy = PolicyBundle::default_policy();
        let now = LocalMoment { weekday: 2, minute_of_day: 600 };

        assert!(policy.evaluate_url("https://www.instagram.com/reels/abc123", now).blocked);
        assert!(policy.evaluate_url("https://m.instagram.com/reel/xyz/", now).blocked);
        assert!(policy.evaluate_url("https://instagram.com/explore/", now).blocked);

        assert!(!policy.evaluate_url("https://www.instagram.com/direct/inbox/", now).blocked);
        assert!(!policy.evaluate_url("https://www.instagram.com/direct/t/12345", now).blocked);
        assert!(!policy.evaluate_url("https://www.instagram.com/stories/friend/999/", now).blocked);
    }

    #[test]
    fn youtube_shorts_block_while_watch_videos_stay_allowed() {
        let policy = PolicyBundle::default_policy();
        let now = LocalMoment { weekday: 0, minute_of_day: 800 };

        assert!(policy.evaluate_url("https://www.youtube.com/shorts/dQw4w9WgXcQ", now).blocked);
        assert!(!policy.evaluate_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ", now).blocked);
    }

    #[test]
    fn protected_system_packages_cannot_be_blocked_or_validated() {
        let mut policy = PolicyBundle::default_policy();
        let now = LocalMoment { weekday: 0, minute_of_day: 600 };
        policy.rules.push(Rule {
            id: "bad-settings-lock".into(),
            label: None,
            target: Target::AppPackage("com.android.settings".into()),
            enabled: true,
            schedule: None,
        });
        assert!(policy.validate().is_err());
        assert!(!policy.evaluate_app_package("com.android.settings", now).blocked);
        assert!(!policy.evaluate_app_package("app.focusforge.android", now).blocked);
    }

    #[test]
    fn hosts_export_includes_only_enabled_domains_and_markers() {
        let mut policy = PolicyBundle::default_policy();
        policy.rules.iter_mut().find(|r| r.id == "tiktok-domain").unwrap().enabled = true;
        let hosts = policy.export_hosts_block();
        assert!(hosts.contains("# BEGIN FOCUSFORGE"));
        assert!(hosts.contains("0.0.0.0 tiktok.com"));
        assert!(hosts.contains("0.0.0.0 www.tiktok.com"));
        assert!(!hosts.contains("instagram.com"));
        assert!(hosts.contains("# END FOCUSFORGE"));
    }

    #[test]
    fn dnsmasq_export_formats_enabled_domains() {
        let mut policy = PolicyBundle::default_policy();
        policy.rules.iter_mut().find(|r| r.id == "tiktok-domain").unwrap().enabled = true;
        let cfg = policy.export_dnsmasq();
        assert!(cfg.contains("address=/tiktok.com/0.0.0.0"));
    }

    #[test]
    fn master_disabled_allows_everything() {
        let mut policy = PolicyBundle::default_policy();
        policy.master_enabled = false;
        let now = LocalMoment { weekday: 0, minute_of_day: 600 };
        assert!(!policy.evaluate_url("https://www.instagram.com/reels/abc", now).blocked);
    }
}
