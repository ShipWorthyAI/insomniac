use std::path::Path;

mod load;
#[cfg(test)]
mod tests;

pub use load::{
    JsonConfig, load_config_from_path, load_overrides_from_path, load_overrides_from_slice,
    save_config_to_path,
};

/// Largest interval (minutes) that converts to nanoseconds without overflowing `u64`.
pub const MAX_INTERVAL_MINUTES: u32 = (u64::MAX / (60 * 1_000_000_000)) as u32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub interval_minutes: u32,
    pub dry_run: bool,
    pub verbose: bool,
    pub allow_display_sleep: bool,
    /// Skip blink when user input occurred within this many seconds. `0` disables idle gating.
    pub idle_threshold_seconds: u32,
    /// Daily blink window start (`HH:MM`, 24h). Requires `schedule_end` when set.
    pub schedule_start: Option<String>,
    /// Daily blink window end (`HH:MM`, 24h). Requires `schedule_start` when set.
    pub schedule_end: Option<String>,
    /// Optional weekday mask (`mon,tue`, `weekdays`, or bitmask `1`-`127`). Empty = all days.
    pub schedule_weekdays: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overrides {
    pub interval_minutes: Option<u32>,
    pub dry_run: Option<bool>,
    pub verbose: Option<bool>,
    pub allow_display_sleep: Option<bool>,
    pub idle_threshold_seconds: Option<u32>,
    pub schedule_start: Option<String>,
    pub schedule_end: Option<String>,
    pub schedule_weekdays: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Json,
    Toml,
    Yaml,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    UnknownConfigFormat,
    InvalidInterval,
    InvalidNumber,
    InvalidBoolean,
    MalformedConfigLine,
    UnknownConfigKey(String),
    Overflow,
    Io,
    JsonParse,
    UnknownField,
    InvalidSchedule,
}

impl ConfigError {
    pub fn name(&self) -> String {
        match self {
            Self::UnknownConfigFormat => "UnknownConfigFormat".to_string(),
            Self::InvalidInterval => "InvalidInterval".to_string(),
            Self::InvalidNumber => "InvalidNumber".to_string(),
            Self::InvalidBoolean => "InvalidBoolean".to_string(),
            Self::MalformedConfigLine => "MalformedConfigLine".to_string(),
            Self::UnknownConfigKey(key) => format!("UnknownConfigKey: {key}"),
            Self::Overflow => "Overflow".to_string(),
            Self::Io => "Io".to_string(),
            Self::JsonParse => "JsonParse".to_string(),
            Self::UnknownField => "UnknownField".to_string(),
            Self::InvalidSchedule => "InvalidSchedule".to_string(),
        }
    }
}

pub fn defaults() -> Config {
    Config {
        interval_minutes: 3,
        dry_run: false,
        verbose: false,
        allow_display_sleep: true,
        idle_threshold_seconds: 0,
        schedule_start: None,
        schedule_end: None,
        schedule_weekdays: None,
    }
}

pub fn apply_overrides(base: Config, overrides: Overrides) -> Config {
    let mut cfg = base;
    if let Some(value) = overrides.interval_minutes {
        cfg.interval_minutes = value;
    }
    if let Some(value) = overrides.dry_run {
        cfg.dry_run = value;
    }
    if let Some(value) = overrides.verbose {
        cfg.verbose = value;
    }
    if let Some(value) = overrides.allow_display_sleep {
        cfg.allow_display_sleep = value;
    }
    if let Some(value) = overrides.idle_threshold_seconds {
        cfg.idle_threshold_seconds = value;
    }
    if let Some(value) = overrides.schedule_start {
        cfg.schedule_start = Some(value);
    }
    if let Some(value) = overrides.schedule_end {
        cfg.schedule_end = Some(value);
    }
    if let Some(value) = overrides.schedule_weekdays {
        cfg.schedule_weekdays = Some(value);
    }
    cfg
}

pub fn validate(cfg: &Config) -> Result<(), ConfigError> {
    if !is_valid_interval_minutes(cfg.interval_minutes) {
        return Err(ConfigError::InvalidInterval);
    }
    crate::schedule::schedule_from_config(cfg)?;
    Ok(())
}

pub fn is_valid_interval_minutes(interval_minutes: u32) -> bool {
    interval_minutes != 0 && interval_minutes <= MAX_INTERVAL_MINUTES
}

pub fn interval_to_nanos(interval_minutes: u32) -> Result<u64, ConfigError> {
    let minutes = interval_minutes as u64;
    let seconds = minutes.checked_mul(60).ok_or(ConfigError::Overflow)?;
    seconds
        .checked_mul(1_000_000_000)
        .ok_or(ConfigError::Overflow)
}

pub fn format_invalid_interval_message() -> String {
    format!("interval must be between 1 and {MAX_INTERVAL_MINUTES} minutes")
}

pub fn detect_format_from_path(path: &str) -> Option<Format> {
    let ext = Path::new(path).extension()?.to_str()?;
    match ext {
        "json" => Some(Format::Json),
        "toml" => Some(Format::Toml),
        "yaml" | "yml" => Some(Format::Yaml),
        _ => None,
    }
}
