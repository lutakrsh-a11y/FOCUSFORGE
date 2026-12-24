use serde::{Deserialize, Serialize};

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
pub enum Target {
    AppPackage(String),
    Domain(String),
    UrlPrefix { host: String, path_prefix: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub target: Target,
    pub enabled: bool,
    pub schedule: Option<Schedule>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMoment {
    /// Monday = 0 .. Sunday = 6.
    pub weekday: u8,
    /// 0 .. 1439.
    pub minute_of_day: u16,
}

impl Schedule {
    pub fn is_active_at(&self, moment: LocalMoment) -> bool {
        if moment.weekday > 6 || moment.minute_of_day > 1439 {
            return false;
        }
        if self.start_minute > 1439 || self.end_minute > 1439 {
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
            target: Target::AppPackage("com.instagram.android".into()),
            enabled: false,
            schedule: None,
        };
        assert!(!rule.is_active_at(LocalMoment { weekday: 0, minute_of_day: 900 }));
    }
}
