use chrono::{Datelike, Local, Timelike, Weekday};

use crate::config::ConfigError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeOfDay {
    pub hour: u8,
    pub minute: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScheduleConfig {
    pub start: Option<TimeOfDay>,
    pub end: Option<TimeOfDay>,
    /// Bitmask: Mon=1 … Sun=64. `0` means all days.
    pub weekdays: u8,
}

impl ScheduleConfig {
    pub fn is_enabled(&self) -> bool {
        self.start.is_some() && self.end.is_some()
    }
}

pub fn schedule_from_config(cfg: &crate::config::Config) -> Result<ScheduleConfig, ConfigError> {
    let start = cfg
        .schedule_start
        .as_deref()
        .map(parse_time_of_day)
        .transpose()?;
    let end = cfg
        .schedule_end
        .as_deref()
        .map(parse_time_of_day)
        .transpose()?;
    let weekdays = parse_weekday_mask(cfg.schedule_weekdays.as_deref())?;

    if start.is_some() ^ end.is_some() {
        return Err(ConfigError::InvalidSchedule);
    }

    Ok(ScheduleConfig {
        start,
        end,
        weekdays,
    })
}

pub fn parse_time_of_day(value: &str) -> Result<TimeOfDay, ConfigError> {
    let trimmed = value.trim();
    let Some((hour_str, minute_str)) = trimmed.split_once(':') else {
        return Err(ConfigError::InvalidSchedule);
    };
    if hour_str.len() != 2 || minute_str.len() != 2 {
        return Err(ConfigError::InvalidSchedule);
    }
    if !hour_str.bytes().all(|b| b.is_ascii_digit())
        || !minute_str.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(ConfigError::InvalidSchedule);
    }
    let hour: u8 = hour_str.parse().map_err(|_| ConfigError::InvalidSchedule)?;
    let minute: u8 = minute_str
        .parse()
        .map_err(|_| ConfigError::InvalidSchedule)?;
    if hour > 23 || minute > 59 {
        return Err(ConfigError::InvalidSchedule);
    }
    Ok(TimeOfDay { hour, minute })
}

pub fn parse_weekday_mask(value: Option<&str>) -> Result<u8, ConfigError> {
    let Some(raw) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(0);
    };

    if raw.bytes().all(|b| b.is_ascii_digit()) {
        let mask: u8 = raw.parse().map_err(|_| ConfigError::InvalidSchedule)?;
        if mask == 0 || mask > 127 {
            return Err(ConfigError::InvalidSchedule);
        }
        return Ok(mask);
    }

    let mut mask = 0u8;
    for part in raw.split(',') {
        let token = part.trim().to_ascii_lowercase();
        if token.is_empty() {
            continue;
        }
        let bit = weekday_token_to_bit(&token)?;
        mask |= bit;
    }
    if mask == 0 {
        return Err(ConfigError::InvalidSchedule);
    }
    Ok(mask)
}

fn weekday_token_to_bit(token: &str) -> Result<u8, ConfigError> {
    match token {
        "mon" | "monday" => Ok(1),
        "tue" | "tuesday" => Ok(2),
        "wed" | "wednesday" => Ok(4),
        "thu" | "thursday" => Ok(8),
        "fri" | "friday" => Ok(16),
        "sat" | "saturday" => Ok(32),
        "sun" | "sunday" => Ok(64),
        "weekdays" => Ok(31),
        "weekends" => Ok(96),
        _ => Err(ConfigError::InvalidSchedule),
    }
}

pub fn is_within_window(schedule: ScheduleConfig, now: chrono::DateTime<Local>) -> bool {
    if !schedule.is_enabled() {
        return true;
    }

    if schedule.weekdays != 0 {
        let weekday_bit = weekday_to_bit(now.weekday());
        if schedule.weekdays & weekday_bit == 0 {
            return false;
        }
    }

    let start = schedule.start.expect("enabled schedule has start");
    let end = schedule.end.expect("enabled schedule has end");
    let current_minutes = now.hour() * 60 + now.minute();
    let start_minutes = u32::from(start.hour) * 60 + u32::from(start.minute);
    let end_minutes = u32::from(end.hour) * 60 + u32::from(end.minute);

    if start_minutes <= end_minutes {
        current_minutes >= start_minutes && current_minutes < end_minutes
    } else {
        // Overnight window (e.g. 22:00–06:00).
        current_minutes >= start_minutes || current_minutes < end_minutes
    }
}

fn weekday_to_bit(weekday: Weekday) -> u8 {
    match weekday {
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 4,
        Weekday::Thu => 8,
        Weekday::Fri => 16,
        Weekday::Sat => 32,
        Weekday::Sun => 64,
    }
}

pub fn now_local() -> chrono::DateTime<Local> {
    Local::now()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn parse_time_of_day_accepts_hh_mm() {
        assert_eq!(
            parse_time_of_day("09:00").unwrap(),
            TimeOfDay { hour: 9, minute: 0 }
        );
    }

    #[test]
    fn reject_partial_schedule_times() {
        let mut cfg = crate::config::defaults();
        cfg.schedule_start = Some("09:00".to_string());
        assert_eq!(
            schedule_from_config(&cfg),
            Err(ConfigError::InvalidSchedule)
        );
    }

    #[test]
    fn weekday_mask_parses_named_days() {
        assert_eq!(parse_weekday_mask(Some("mon,fri")).unwrap(), 17);
        assert_eq!(parse_weekday_mask(Some("weekdays")).unwrap(), 31);
    }

    #[test]
    fn within_same_day_window() {
        let schedule = ScheduleConfig {
            start: Some(TimeOfDay { hour: 9, minute: 0 }),
            end: Some(TimeOfDay {
                hour: 17,
                minute: 0,
            }),
            weekdays: 0,
        };
        let morning = Local.with_ymd_and_hms(2026, 6, 28, 10, 0, 0).unwrap();
        let evening = Local.with_ymd_and_hms(2026, 6, 28, 18, 0, 0).unwrap();
        assert!(is_within_window(schedule, morning));
        assert!(!is_within_window(schedule, evening));
    }

    #[test]
    fn respects_weekday_mask() {
        let schedule = ScheduleConfig {
            start: Some(TimeOfDay { hour: 9, minute: 0 }),
            end: Some(TimeOfDay {
                hour: 17,
                minute: 0,
            }),
            weekdays: 1, // Monday only
        };
        let monday = Local.with_ymd_and_hms(2026, 6, 29, 10, 0, 0).unwrap();
        let tuesday = Local.with_ymd_and_hms(2026, 6, 30, 10, 0, 0).unwrap();
        assert!(is_within_window(schedule, monday));
        assert!(!is_within_window(schedule, tuesday));
    }

    #[test]
    fn overnight_window_wraps_midnight() {
        let schedule = ScheduleConfig {
            start: Some(TimeOfDay {
                hour: 22,
                minute: 0,
            }),
            end: Some(TimeOfDay { hour: 6, minute: 0 }),
            weekdays: 0,
        };
        let late = Local.with_ymd_and_hms(2026, 6, 28, 23, 0, 0).unwrap();
        let early = Local.with_ymd_and_hms(2026, 6, 28, 5, 0, 0).unwrap();
        let midday = Local.with_ymd_and_hms(2026, 6, 28, 12, 0, 0).unwrap();
        assert!(is_within_window(schedule, late));
        assert!(is_within_window(schedule, early));
        assert!(!is_within_window(schedule, midday));
    }
}
