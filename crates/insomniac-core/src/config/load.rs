use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{
    Config, ConfigError, Format, Overrides, apply_overrides, defaults, detect_format_from_path,
    validate,
};

#[derive(Debug)]
enum ConfigLoadError {
    Config(ConfigError),
    Json(serde_json::Error),
}

fn config_error_from_load(err: ConfigLoadError) -> ConfigError {
    match err {
        ConfigLoadError::Config(config_err) => config_err,
        ConfigLoadError::Json(json_err) => {
            if json_err.classify() == serde_json::error::Category::Data
                && json_err.to_string().contains("unknown field")
            {
                ConfigError::UnknownField
            } else {
                ConfigError::JsonParse
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JsonConfig {
    pub interval: u32,
    pub dry_run: bool,
    pub verbose: bool,
    #[serde(default = "default_allow_display_sleep")]
    pub allow_display_sleep: bool,
    #[serde(default)]
    pub idle_threshold_seconds: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_start: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_end: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_weekdays: Option<String>,
}

impl JsonConfig {
    pub fn from_config(cfg: Config) -> Self {
        Self {
            interval: cfg.interval_minutes,
            dry_run: cfg.dry_run,
            verbose: cfg.verbose,
            allow_display_sleep: cfg.allow_display_sleep,
            idle_threshold_seconds: cfg.idle_threshold_seconds,
            schedule_start: cfg.schedule_start.clone(),
            schedule_end: cfg.schedule_end.clone(),
            schedule_weekdays: cfg.schedule_weekdays.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonConfigOverrides {
    interval: Option<u32>,
    interval_minutes: Option<u32>,
    dry_run: Option<bool>,
    verbose: Option<bool>,
    allow_display_sleep: Option<bool>,
    idle_threshold_seconds: Option<u32>,
    schedule_start: Option<String>,
    schedule_end: Option<String>,
    schedule_weekdays: Option<String>,
}

pub fn load_config_from_path(path: &Path) -> Result<Config, ConfigError> {
    if !path.exists() {
        return Ok(defaults());
    }
    let overrides = match load_overrides_from_path(path.to_str().ok_or(ConfigError::Io)?) {
        Ok(overrides) => overrides,
        Err(ConfigError::Io) => return Ok(defaults()),
        Err(err) => return Err(err),
    };
    let cfg = apply_overrides(defaults(), overrides);
    validate(&cfg)?;
    Ok(cfg)
}

pub fn save_config_to_path(path: &Path, cfg: Config) -> Result<(), ConfigError> {
    validate(&cfg)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| ConfigError::Io)?;
    }
    let json = serde_json::to_string_pretty(&JsonConfig::from_config(cfg))
        .map_err(|_| ConfigError::JsonParse)?;
    fs::write(path, json).map_err(|_| ConfigError::Io)
}

pub fn load_overrides_from_path(path: &str) -> Result<Overrides, ConfigError> {
    let format = detect_format_from_path(path).ok_or(ConfigError::UnknownConfigFormat)?;
    let data = fs::read_to_string(path).map_err(|_| ConfigError::Io)?;
    load_overrides_from_slice(format, &data)
}

pub fn load_overrides_from_slice(format: Format, data: &str) -> Result<Overrides, ConfigError> {
    load_overrides_from_slice_inner(format, data).map_err(config_error_from_load)
}

fn load_overrides_from_slice_inner(
    format: Format,
    data: &str,
) -> Result<Overrides, ConfigLoadError> {
    match format {
        Format::Json => load_json_overrides(data),
        Format::Toml => load_key_value_overrides(data, '=').map_err(ConfigLoadError::Config),
        Format::Yaml => load_key_value_overrides(data, ':').map_err(ConfigLoadError::Config),
    }
}

fn load_json_overrides(data: &str) -> Result<Overrides, ConfigLoadError> {
    let parsed: JsonConfigOverrides = serde_json::from_str(data).map_err(ConfigLoadError::Json)?;
    let mut overrides = Overrides::default();
    if let Some(value) = parsed.interval {
        overrides.interval_minutes = Some(value);
    }
    if let Some(value) = parsed.interval_minutes {
        overrides.interval_minutes = Some(value);
    }
    if let Some(value) = parsed.dry_run {
        overrides.dry_run = Some(value);
    }
    if let Some(value) = parsed.verbose {
        overrides.verbose = Some(value);
    }
    if let Some(value) = parsed.allow_display_sleep {
        overrides.allow_display_sleep = Some(value);
    }
    if let Some(value) = parsed.idle_threshold_seconds {
        overrides.idle_threshold_seconds = Some(value);
    }
    if let Some(value) = parsed.schedule_start {
        overrides.schedule_start = Some(value);
    }
    if let Some(value) = parsed.schedule_end {
        overrides.schedule_end = Some(value);
    }
    if let Some(value) = parsed.schedule_weekdays {
        overrides.schedule_weekdays = Some(value);
    }
    Ok(overrides)
}

fn load_key_value_overrides(data: &str, separator: char) -> Result<Overrides, ConfigError> {
    let mut overrides = Overrides::default();
    for raw_line in data.lines() {
        let mut line = raw_line.trim_matches(|c: char| c == ' ' || c == '\t' || c == '\r');
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if line.starts_with("---") {
            continue;
        }

        line = strip_inline_comment(line);
        if line.is_empty() {
            continue;
        }

        let Some(idx) = line.find(separator) else {
            return Err(ConfigError::MalformedConfigLine);
        };
        let key = line[..idx].trim_matches(|c: char| c == ' ' || c == '\t');
        let mut value = line[idx + 1..].trim_matches(|c: char| c == ' ' || c == '\t');
        value = trim_quotes(value);

        apply_key_value(&mut overrides, key, value)?;
    }
    Ok(overrides)
}

fn strip_inline_comment(line: &str) -> &str {
    let hash_idx = line.find('#');
    let semi_idx = line.find(';');
    let cut = match (hash_idx, semi_idx) {
        (Some(h), Some(s)) => h.min(s),
        (Some(h), None) => h,
        (None, Some(s)) => s,
        (None, None) => line.len(),
    };
    line[..cut].trim_matches(|c: char| c == ' ' || c == '\t')
}

fn trim_quotes(value: &str) -> &str {
    if value.len() < 2 {
        return value;
    }
    let first = value.as_bytes()[0];
    let last = value.as_bytes()[value.len() - 1];
    if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

fn apply_key_value(overrides: &mut Overrides, key: &str, value: &str) -> Result<(), ConfigError> {
    if key.eq_ignore_ascii_case("interval") || key.eq_ignore_ascii_case("interval_minutes") {
        overrides.interval_minutes = Some(parse_unsigned(value)?);
        return Ok(());
    }
    if key.eq_ignore_ascii_case("dry_run") || key.eq_ignore_ascii_case("dry-run") {
        overrides.dry_run = Some(parse_bool(value)?);
        return Ok(());
    }
    if key.eq_ignore_ascii_case("verbose") {
        overrides.verbose = Some(parse_bool(value)?);
        return Ok(());
    }
    if key.eq_ignore_ascii_case("allow_display_sleep")
        || key.eq_ignore_ascii_case("allow-display-sleep")
    {
        overrides.allow_display_sleep = Some(parse_bool(value)?);
        return Ok(());
    }
    if key.eq_ignore_ascii_case("idle_threshold")
        || key.eq_ignore_ascii_case("idle_threshold_seconds")
    {
        overrides.idle_threshold_seconds = Some(parse_unsigned(value)?);
        return Ok(());
    }
    if key.eq_ignore_ascii_case("schedule_start") {
        overrides.schedule_start = Some(value.to_string());
        return Ok(());
    }
    if key.eq_ignore_ascii_case("schedule_end") {
        overrides.schedule_end = Some(value.to_string());
        return Ok(());
    }
    if key.eq_ignore_ascii_case("schedule_weekdays") {
        overrides.schedule_weekdays = Some(value.to_string());
        return Ok(());
    }

    Err(ConfigError::UnknownConfigKey(key.to_string()))
}

pub(super) fn parse_unsigned(value: &str) -> Result<u32, ConfigError> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ConfigError::InvalidNumber);
    }
    value.parse().map_err(|_| ConfigError::InvalidNumber)
}

fn parse_bool(value: &str) -> Result<bool, ConfigError> {
    if value.eq_ignore_ascii_case("true")
        || value.eq_ignore_ascii_case("yes")
        || value.eq_ignore_ascii_case("on")
    {
        return Ok(true);
    }
    if value.eq_ignore_ascii_case("false")
        || value.eq_ignore_ascii_case("no")
        || value.eq_ignore_ascii_case("off")
    {
        return Ok(false);
    }
    Err(ConfigError::InvalidBoolean)
}

const fn default_allow_display_sleep() -> bool {
    true
}
