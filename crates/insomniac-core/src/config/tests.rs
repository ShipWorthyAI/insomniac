use std::fs;

use super::load::parse_unsigned;
use super::*;

#[test]
fn parse_json_config_overrides() {
    let json =
        r#"{"interval": 5, "dry_run": true, "verbose": false, "allow_display_sleep": false}"#;
    let overrides = load_overrides_from_slice(Format::Json, json).unwrap();
    assert_eq!(overrides.interval_minutes, Some(5));
    assert_eq!(overrides.dry_run, Some(true));
    assert_eq!(overrides.verbose, Some(false));
    assert_eq!(overrides.allow_display_sleep, Some(false));
}

#[test]
fn parse_toml_config_overrides() {
    let toml = "interval = 10\ndry_run = false\nverbose = true\nallow_display_sleep = false";
    let overrides = load_overrides_from_slice(Format::Toml, toml).unwrap();
    assert_eq!(overrides.interval_minutes, Some(10));
    assert_eq!(overrides.dry_run, Some(false));
    assert_eq!(overrides.verbose, Some(true));
    assert_eq!(overrides.allow_display_sleep, Some(false));
}

#[test]
fn parse_yaml_config_overrides() {
    let yaml = "interval: 7\ndry_run: true\nverbose: false\nallow_display_sleep: false";
    let overrides = load_overrides_from_slice(Format::Yaml, yaml).unwrap();
    assert_eq!(overrides.interval_minutes, Some(7));
    assert_eq!(overrides.dry_run, Some(true));
    assert_eq!(overrides.verbose, Some(false));
    assert_eq!(overrides.allow_display_sleep, Some(false));
}

#[test]
fn reject_malformed_key_value_line_without_separator() {
    let toml = "interval = 3\nnot_a_key_value_line\n";
    assert_eq!(
        load_overrides_from_slice(Format::Toml, toml),
        Err(ConfigError::MalformedConfigLine)
    );

    let yaml = "interval: 3\nnot_a_key_value_line\n";
    assert_eq!(
        load_overrides_from_slice(Format::Yaml, yaml),
        Err(ConfigError::MalformedConfigLine)
    );
}

#[test]
fn reject_empty_interval_value_in_key_value_config() {
    let toml = "interval =\n";
    assert_eq!(
        load_overrides_from_slice(Format::Toml, toml),
        Err(ConfigError::InvalidNumber)
    );

    let yaml = "interval:\n";
    assert_eq!(
        load_overrides_from_slice(Format::Yaml, yaml),
        Err(ConfigError::InvalidNumber)
    );
}

#[test]
fn reject_invalid_boolean_in_key_value_config() {
    let toml = "dry_run = maybe\n";
    assert_eq!(
        load_overrides_from_slice(Format::Toml, toml),
        Err(ConfigError::InvalidBoolean)
    );

    let yaml = "dry_run: maybe\n";
    assert_eq!(
        load_overrides_from_slice(Format::Yaml, yaml),
        Err(ConfigError::InvalidBoolean)
    );
}

#[test]
fn reject_non_numeric_interval_in_key_value_config() {
    let toml = "interval = five\n";
    assert_eq!(
        load_overrides_from_slice(Format::Toml, toml),
        Err(ConfigError::InvalidNumber)
    );

    let yaml = "interval: five\n";
    assert_eq!(
        load_overrides_from_slice(Format::Yaml, yaml),
        Err(ConfigError::InvalidNumber)
    );
}

#[test]
fn reject_invalid_digit_grammar_in_parse_unsigned() {
    for value in ["1_000", "1__0", "+5", " 5", "5 ", ""] {
        assert_eq!(
            parse_unsigned(value),
            Err(ConfigError::InvalidNumber),
            "value: {value}"
        );
    }
}

#[test]
fn reject_invalid_interval_grammar_in_key_value_config() {
    // Whitespace around values is trimmed before parsing; only test tokens that stay invalid.
    for value in ["1_000", "1__0", "+5", ""] {
        let toml = format!("interval = {value}\n");
        assert_eq!(
            load_overrides_from_slice(Format::Toml, &toml),
            Err(ConfigError::InvalidNumber),
            "toml value: {value}"
        );

        let yaml = format!("interval: {value}\n");
        assert_eq!(
            load_overrides_from_slice(Format::Yaml, &yaml),
            Err(ConfigError::InvalidNumber),
            "yaml value: {value}"
        );
    }
}

#[test]
fn parse_plain_digit_interval_in_key_value_config() {
    let toml = "interval = 1000\n";
    let overrides = load_overrides_from_slice(Format::Toml, toml).unwrap();
    assert_eq!(overrides.interval_minutes, Some(1000));

    let yaml = "interval: 1000\n";
    let overrides = load_overrides_from_slice(Format::Yaml, yaml).unwrap();
    assert_eq!(overrides.interval_minutes, Some(1000));
}

#[test]
fn reject_unknown_config_keys() {
    let toml = "interval = 3\nfoo = 1\n";
    assert_eq!(
        load_overrides_from_slice(Format::Toml, toml),
        Err(ConfigError::UnknownConfigKey("foo".to_string()))
    );

    let yaml = "intervall: 5\n";
    assert_eq!(
        load_overrides_from_slice(Format::Yaml, yaml),
        Err(ConfigError::UnknownConfigKey("intervall".to_string()))
    );
}

#[test]
fn skip_valid_comments_in_key_value_config() {
    let toml = "# leading comment\ninterval = 3\ndry_run = true # inline comment\n; semicolon comment\nverbose = false";
    let overrides = load_overrides_from_slice(Format::Toml, toml).unwrap();
    assert_eq!(overrides.interval_minutes, Some(3));
    assert_eq!(overrides.dry_run, Some(true));
    assert_eq!(overrides.verbose, Some(false));

    let yaml =
        "# leading comment\ninterval: 4\ndry_run: false # inline comment\n---\nverbose: true";
    let overrides = load_overrides_from_slice(Format::Yaml, yaml).unwrap();
    assert_eq!(overrides.interval_minutes, Some(4));
    assert_eq!(overrides.dry_run, Some(false));
    assert_eq!(overrides.verbose, Some(true));
}

#[test]
fn max_interval_minutes_is_u64_safe() {
    let ns = interval_to_nanos(MAX_INTERVAL_MINUTES).unwrap();
    assert!(ns > 0);
    assert_eq!(
        interval_to_nanos(MAX_INTERVAL_MINUTES + 1),
        Err(ConfigError::Overflow)
    );
}

#[test]
fn validate_rejects_zero_interval() {
    let mut cfg = defaults();
    cfg.interval_minutes = 0;
    assert_eq!(validate(&cfg), Err(ConfigError::InvalidInterval));
}

#[test]
fn validate_accepts_maximum_allowed_interval() {
    let mut cfg = defaults();
    cfg.interval_minutes = MAX_INTERVAL_MINUTES;
    validate(&cfg).unwrap();
    let ns = interval_to_nanos(cfg.interval_minutes).unwrap();
    assert_eq!(ns, MAX_INTERVAL_MINUTES as u64 * 60 * 1_000_000_000);
}

#[test]
fn validate_rejects_overflow_sized_interval() {
    let mut cfg = defaults();
    cfg.interval_minutes = MAX_INTERVAL_MINUTES + 1;
    assert_eq!(validate(&cfg), Err(ConfigError::InvalidInterval));
    assert_eq!(
        interval_to_nanos(cfg.interval_minutes),
        Err(ConfigError::Overflow)
    );
}

#[test]
fn format_invalid_interval_message_contains_bounds() {
    let msg = format_invalid_interval_message();
    assert!(msg.contains('1'));
    assert!(msg.contains("307445734"));
}

#[test]
fn reject_unknown_json_field_as_unknown_field() {
    let json = r#"{"foo": 1}"#;
    assert_eq!(
        load_overrides_from_slice(Format::Json, json),
        Err(ConfigError::UnknownField)
    );
}

#[test]
fn save_and_load_config_round_trip() {
    let dir = std::env::temp_dir().join(format!("insomniac-config-test-{}", std::process::id()));
    let path = dir.join("config.json");
    let _ = fs::remove_dir_all(&dir);

    let mut cfg = defaults();
    cfg.interval_minutes = 5;
    cfg.dry_run = true;
    cfg.verbose = true;
    cfg.allow_display_sleep = false;

    save_config_to_path(&path, cfg.clone()).unwrap();
    let loaded = load_config_from_path(&path).unwrap();
    assert_eq!(loaded, cfg);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parse_idle_threshold_from_key_value_config() {
    let toml = "idle_threshold_seconds = 45\n";
    let overrides = load_overrides_from_slice(Format::Toml, toml).unwrap();
    assert_eq!(overrides.idle_threshold_seconds, Some(45));
}

#[test]
fn load_config_from_missing_path_returns_defaults() {
    let path =
        std::env::temp_dir().join(format!("insomniac-missing-config-{}", std::process::id()));
    assert_eq!(load_config_from_path(&path).unwrap(), defaults());
}

#[test]
fn defaults_allow_display_sleep() {
    assert!(defaults().allow_display_sleep);
}
