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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RuleCategory {
    Social,
    Video,
    News,
    Gaming,
    #[default]
    Custom,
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
    #[serde(default)]
    pub category: RuleCategory,
    pub target: Target,
    pub enabled: bool,
    pub schedule: Option<Schedule>,
}

/// Explicitly preserved URL prefixes or domains that always take precedence over block rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllowEntry {
    pub id: String,
    pub target: Target,
}

/// Local focus-session state shared across platforms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct FocusSession {
    pub active: bool,
    pub label: String,
    pub duration_minutes: u32,
    pub started_epoch_sec: u64,
    pub ends_epoch_sec: u64,
}

impl FocusSession {
    pub fn start(now_epoch_sec: u64, duration_minutes: u32, label: impl Into<String>) -> Self {
        let clamped_min = duration_minutes.max(1);
        Self {
            active: true,
            label: label.into(),
            duration_minutes: clamped_min,
            started_epoch_sec: now_epoch_sec,
            ends_epoch_sec: now_epoch_sec.saturating_add(u64::from(clamped_min) * 60),
        }
    }

    pub fn pause(&mut self) {
        self.active = false;
        self.ends_epoch_sec = 0;
    }

    pub fn is_active_at(&self, now_epoch_sec: u64) -> bool {
        self.active && now_epoch_sec < self.ends_epoch_sec
    }

    pub fn remaining_seconds(&self, now_epoch_sec: u64) -> u64 {
        if !self.is_active_at(now_epoch_sec) {
            return 0;
        }
        self.ends_epoch_sec.saturating_sub(now_epoch_sec)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyBundle {
    pub schema_version: u32,
    pub master_enabled: bool,
    #[serde(default)]
    pub allowlist: Vec<AllowEntry>,
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub session: FocusSession,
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
    pub allowed_by_exception: bool,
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

/// Normalizes a domain or host string to lowercase without leading/trailing dots, port, or `www.`.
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

fn target_matches_url(target: &Target, host: &str, path: &str) -> bool {
    match target {
        Target::Domain(domain) => host_matches(host, domain),
        Target::UrlPrefix {
            host: rule_host,
            path_prefix,
        } => host_matches(host, rule_host) && path.starts_with(path_prefix.as_str()),
        Target::AppPackage(_) => false,
    }
}

impl PolicyBundle {
    pub fn default_policy() -> Self {
        Self {
            schema_version: POLICY_SCHEMA_VERSION,
            master_enabled: true,
            allowlist: vec![
                AllowEntry {
                    id: "allow-ig-direct".into(),
                    target: Target::UrlPrefix {
                        host: "instagram.com".into(),
                        path_prefix: "/direct".into(),
                    },
                },
                AllowEntry {
                    id: "allow-ig-stories".into(),
                    target: Target::UrlPrefix {
                        host: "instagram.com".into(),
                        path_prefix: "/stories".into(),
                    },
                },
                AllowEntry {
                    id: "allow-yt-watch".into(),
                    target: Target::UrlPrefix {
                        host: "youtube.com".into(),
                        path_prefix: "/watch".into(),
                    },
                },
                AllowEntry {
                    id: "allow-yt-search".into(),
                    target: Target::UrlPrefix {
                        host: "youtube.com".into(),
                        path_prefix: "/results".into(),
                    },
                },
                AllowEntry {
                    id: "allow-yt-subs".into(),
                    target: Target::UrlPrefix {
                        host: "youtube.com".into(),
                        path_prefix: "/feed/subscriptions".into(),
                    },
                },
                AllowEntry {
                    id: "allow-yt-playlist".into(),
                    target: Target::UrlPrefix {
                        host: "youtube.com".into(),
                        path_prefix: "/playlist".into(),
                    },
                },
            ],
            rules: vec![
                Rule {
                    id: "ig-explore".into(),
                    label: Some("Instagram Explore".into()),
                    category: RuleCategory::Social,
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
                    category: RuleCategory::Social,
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
                    category: RuleCategory::Social,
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
                    category: RuleCategory::Video,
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
                    category: RuleCategory::Social,
                    target: Target::Domain("tiktok.com".into()),
                    enabled: false,
                    schedule: None,
                },
                Rule {
                    id: "android-tiktok".into(),
                    label: Some("TikTok Android App".into()),
                    category: RuleCategory::Social,
                    target: Target::AppPackage("com.zhiliaoapp.musically".into()),
                    enabled: false,
                    schedule: None,
                },
            ],
            session: FocusSession::default(),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != POLICY_SCHEMA_VERSION {
            return Err(format!(
                "Unsupported schema_version {} (expected {})",
                self.schema_version, POLICY_SCHEMA_VERSION
            ));
        }
        for allow in &self.allowlist {
            if allow.id.trim().is_empty() {
                return Err("Allowlist entry id cannot be empty".into());
            }
            if let Target::UrlPrefix { host, path_prefix } = &allow.target {
                if normalize_host(host).is_empty() || !path_prefix.starts_with('/') {
                    return Err(format!("Invalid allowlist URL prefix '{}'", allow.id));
                }
            }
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
                allowed_by_exception: false,
                matched_rule_ids: vec![],
                reason: "Master shield is disabled".into(),
            };
        }
        let Some((host, path)) = parse_url_parts(raw_url) else {
            return EvaluationResult {
                blocked: false,
                allowed_by_exception: false,
                matched_rule_ids: vec![],
                reason: "Unparseable or empty URL".into(),
            };
        };

        // Allowlist exceptions always win so messaging, Stories, and learning paths stay safe.
        if let Some(entry) = self
            .allowlist
            .iter()
            .find(|a| target_matches_url(&a.target, &host, &path))
        {
            return EvaluationResult {
                blocked: false,
                allowed_by_exception: true,
                matched_rule_ids: vec![entry.id.clone()],
                reason: format!("Allowed by exception '{}': {}{}", entry.id, host, path),
            };
        }

        let matched: Vec<String> = self
            .rules
            .iter()
            .filter(|r| r.is_active_at(moment) && target_matches_url(&r.target, &host, &path))
            .map(|r| r.id.clone())
            .collect();

        if matched.is_empty() {
            EvaluationResult {
                blocked: false,
                allowed_by_exception: false,
                matched_rule_ids: matched,
                reason: format!("Allowed: {}{}", host, path),
            }
        } else {
            EvaluationResult {
                blocked: true,
                allowed_by_exception: false,
                matched_rule_ids: matched.clone(),
                reason: format!("Blocked by rule(s): {}", matched.join(", ")),
            }
        }
    }

    pub fn evaluate_app_package(&self, package: &str, moment: LocalMoment) -> EvaluationResult {
        if !self.master_enabled {
            return EvaluationResult {
                blocked: false,
                allowed_by_exception: false,
                matched_rule_ids: vec![],
                reason: "Master shield is disabled".into(),
            };
        }
        if is_protected_system_package(package) {
            return EvaluationResult {
                blocked: false,
                allowed_by_exception: true,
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
                allowed_by_exception: false,
                matched_rule_ids: matched,
                reason: format!("Allowed app: {}", package),
            }
        } else {
            EvaluationResult {
                blocked: true,
                allowed_by_exception: false,
                matched_rule_ids: matched.clone(),
                reason: format!("Blocked by rule(s): {}", matched.join(", ")),
            }
        }
    }

    /// Exports enabled domain-level rules as a clean, reversible hosts block snippet.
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

    /// Round-trip local config parser with strict validation.
    pub fn from_json_str(json: &str) -> Result<Self, String> {
        let bundle: Self = serde_json::from_str(json)
            .map_err(|e| format!("Invalid policy JSON: {}", e))?;
        bundle.validate()?;
        Ok(bundle)
    }

    pub fn to_json_pretty(&self) -> Result<String, String> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize policy: {}", e))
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
            category: RuleCategory::Social,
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

        let dm = policy.evaluate_url("https://www.instagram.com/direct/inbox/", now);
        assert!(!dm.blocked);
        assert!(dm.allowed_by_exception);
        assert!(!policy.evaluate_url("https://www.instagram.com/stories/friend/999/", now).blocked);
    }

    #[test]
    fn youtube_shorts_block_while_watch_search_subs_playlists_stay_allowed() {
        let policy = PolicyBundle::default_policy();
        let now = LocalMoment { weekday: 0, minute_of_day: 800 };

        assert!(policy.evaluate_url("https://www.youtube.com/shorts/dQw4w9WgXcQ", now).blocked);
        assert!(!policy.evaluate_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ", now).blocked);
        assert!(!policy.evaluate_url("https://www.youtube.com/results?search_query=rust", now).blocked);
        assert!(!policy.evaluate_url("https://www.youtube.com/feed/subscriptions", now).blocked);
        assert!(!policy.evaluate_url("https://www.youtube.com/playlist?list=PL123", now).blocked);
    }

    #[test]
    fn allowlist_overrides_domain_block_for_essential_paths() {
        let mut policy = PolicyBundle::default_policy();
        policy.rules.push(Rule {
            id: "ig-all".into(),
            label: Some("All IG".into()),
            category: RuleCategory::Social,
            target: Target::Domain("instagram.com".into()),
            enabled: true,
            schedule: None,
        });
        let now = LocalMoment { weekday: 0, minute_of_day: 600 };
        assert!(policy.evaluate_url("https://www.instagram.com/reels/1", now).blocked);
        assert!(!policy.evaluate_url("https://www.instagram.com/direct/inbox/", now).blocked);
    }

    #[test]
    fn focus_session_start_countdown_and_pause_work() {
        let mut session = FocusSession::start(1_000, 25, "Deep study");
        assert!(session.is_active_at(1_000));
        assert_eq!(session.remaining_seconds(1_600), 900);
        assert!(!session.is_active_at(2_500));
        session.pause();
        assert!(!session.is_active_at(1_100));
        assert_eq!(session.remaining_seconds(1_100), 0);
    }

    #[test]
    fn policy_json_round_trips_and_rejects_corrupt_input() {
        let policy = PolicyBundle::default_policy();
        let json = policy.to_json_pretty().unwrap();
        let parsed = PolicyBundle::from_json_str(&json).unwrap();
        assert_eq!(parsed.rules.len(), policy.rules.len());
        assert_eq!(parsed.allowlist.len(), policy.allowlist.len());
        assert!(PolicyBundle::from_json_str("{not valid json").is_err());
    }

    #[test]
    fn protected_system_packages_cannot_be_blocked_or_validated() {
        let mut policy = PolicyBundle::default_policy();
        let now = LocalMoment { weekday: 0, minute_of_day: 600 };
        policy.rules.push(Rule {
            id: "bad-settings-lock".into(),
            label: None,
            category: RuleCategory::Custom,
            target: Target::AppPackage("com.android.settings".into()),
            enabled: true,
            schedule: None,
        });
        assert!(policy.validate().is_err());
        assert!(!policy.evaluate_app_package("com.android.settings", now).blocked);
        assert!(!policy.evaluate_app_package("app.focusforge.android", now).blocked);
    }

    #[test]
    fn hosts_and_dnsmasq_export_only_enabled_domains() {
        let mut policy = PolicyBundle::default_policy();
        policy.rules.iter_mut().find(|r| r.id == "tiktok-domain").unwrap().enabled = true;
        let hosts = policy.export_hosts_block();
        assert!(hosts.contains("# BEGIN FOCUSFORGE"));
        assert!(hosts.contains("0.0.0.0 tiktok.com"));
        assert!(hosts.contains("0.0.0.0 www.tiktok.com"));
        assert!(!hosts.contains("instagram.com"));
        assert!(hosts.contains("# END FOCUSFORGE"));
        assert!(policy.export_dnsmasq().contains("address=/tiktok.com/0.0.0.0"));
    }

    #[test]
    fn master_disabled_allows_everything() {
        let mut policy = PolicyBundle::default_policy();
        policy.master_enabled = false;
        let now = LocalMoment { weekday: 0, minute_of_day: 600 };
        assert!(!policy.evaluate_url("https://www.instagram.com/reels/abc", now).blocked);
    }
}
