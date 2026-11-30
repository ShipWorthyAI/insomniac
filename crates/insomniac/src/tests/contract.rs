use crate::blink;
use crate::cli;
use crate::config;
use insomniac_core::engine::EngineEvent;
use rand::SeedableRng;
use rand::rngs::StdRng;

use super::{
    IntegrationMouse, format_dry_run_log, format_startup_log, merge_config_from_file_and_cli,
};

const CONTRACT_HELP_TEXT: &str = "\
insomniac - macOS cursor blink to keep the machine awake

Usage:
  insomniac --interval 3 --dry-run --verbose
  insomniac --config config.json

Options:
  --interval <minutes>   Interval between blinks (default: 3)
  --dry-run              Log actions without moving the cursor
  --verbose              Enable debug logging
  --config <path>        Load config file (json, toml, yaml)
  --idle-threshold <sec> Skip blink while user active within N seconds (0=off)
  --schedule-start <HH:MM> Daily blink window start (requires --schedule-end)
  --schedule-end <HH:MM>   Daily blink window end (requires --schedule-start)
  --schedule-weekdays <d>  Weekday mask: mon,tue or weekdays (optional)
  --once                 Perform one blink cycle and exit
  --status               Print effective config and runtime state, then exit
  --version, -V          Show version
  --help, -h             Show this help
";

fn extract_help_text_from_contract(md: &str) -> String {
    let section = md
        .split("## 4. Help Text")
        .nth(1)
        .expect("CLI_CONTRACT.md section 4 missing");
    let block = section
        .split("```text")
        .nth(1)
        .expect("CLI_CONTRACT.md section 4 text fence missing")
        .split("```")
        .next()
        .expect("CLI_CONTRACT.md section 4 closing fence missing");
    format!("{}\n", block.trim())
}

#[test]
fn contract_help_text_matches_section_4() {
    assert_eq!(cli::HELP_TEXT, CONTRACT_HELP_TEXT);
}

#[test]
fn contract_help_text_matches_cli_contract_markdown_section_4() {
    let contract = include_str!("../../../../docs/CLI_CONTRACT.md");
    let expected = extract_help_text_from_contract(contract);
    assert_eq!(cli::HELP_TEXT, expected);
}

#[test]
fn contract_cli_parse_errors_match_section_6() {
    for (err, expected_name) in [
        (cli::ParseError::UnknownArgument, "UnknownArgument"),
        (cli::ParseError::MissingValue, "MissingValue"),
        (cli::ParseError::InvalidValue, "InvalidValue"),
    ] {
        let formatted = cli::format_parse_error(err);
        assert!(
            formatted.starts_with(&format!("Error: {expected_name}\n")),
            "unexpected prefix: {formatted}"
        );
        assert!(
            formatted.ends_with(cli::HELP_TEXT),
            "help text must follow the error line"
        );
    }

    assert_eq!(
        cli::parse_args(&["--not-a-flag"]),
        Err(cli::ParseError::UnknownArgument)
    );
    assert_eq!(
        cli::parse_args(&["--interval"]),
        Err(cli::ParseError::MissingValue)
    );
    assert_eq!(
        cli::parse_args(&["--interval", "abc"]),
        Err(cli::ParseError::InvalidValue)
    );
}

#[test]
fn contract_config_precedence_cli_overrides_file_across_formats() {
    let cases = [
        (
            config::Format::Json,
            r#"{"interval": 4, "dry_run": false, "verbose": false, "allow_display_sleep": false}"#,
        ),
        (
            config::Format::Toml,
            "interval = 4\ndry_run = false\nverbose = false\nallow_display_sleep = false",
        ),
        (
            config::Format::Yaml,
            "interval: 4\ndry_run: false\nverbose: false\nallow_display_sleep: false",
        ),
    ];

    for (format, body) in cases {
        let cfg = merge_config_from_file_and_cli(body, format, &["--interval", "2", "--dry-run"]);
        assert_eq!(cfg.interval_minutes, 2, "format: {format:?}");
        assert!(cfg.dry_run, "format: {format:?}");
        assert!(!cfg.verbose, "format: {format:?}");
        assert!(!cfg.allow_display_sleep, "format: {format:?}");
        assert_eq!(
            format_startup_log(&cfg),
            "Starting insomniac (interval=2m dry_run=true verbose=false)"
        );
    }
}

#[test]
fn contract_dry_run_output_matches_section_8() {
    let cfg = merge_config_from_file_and_cli(
        "interval: 4\ndry_run: false\nverbose: false",
        config::Format::Yaml,
        &["--interval", "2", "--dry-run"],
    );
    let mut mouse = IntegrationMouse {
        position: crate::blink::Point { x: 5.0, y: 5.0 },
        move_calls: 0,
        bounds: crate::blink::Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        },
    };
    let mut rng = StdRng::seed_from_u64(12345);

    let result = blink::perform(&mut mouse, &mut rng, cfg.dry_run).unwrap();
    assert_eq!(mouse.move_calls, 0);
    assert!(!result.did_move);

    let message = format_dry_run_log(&result);
    assert!(
        message.starts_with("Dry run: would blink cursor by ("),
        "message: {message}"
    );
    assert!(message.ends_with(") px"), "message: {message}");

    let event = EngineEvent::DryRun(result);
    let formatted = match event {
        EngineEvent::DryRun(result) => format_dry_run_log(&result),
        _ => panic!("expected DryRun event"),
    };
    assert_ne!(formatted, "Dry run: would blink cursor by (0,0) px");
    assert!(formatted.contains(','));
}

#[test]
fn contract_status_output_format_matches_section_14() {
    let cfg = config::defaults();
    let lines = insomniac_core::runtime_status::format_status_lines_with_runtime(None, &cfg);
    assert_eq!(lines[0], "running: false");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("interval_minutes:"))
    );
    assert!(lines.iter().any(|line| line.starts_with("dry_run:")));
    assert!(lines.iter().any(|line| line.starts_with("verbose:")));
}

#[test]
fn contract_once_flag_is_parsed() {
    let options = cli::parse_args(&["--once", "--dry-run"]).unwrap();
    assert!(options.run_once);
    assert_eq!(options.dry_run, Some(true));
}

#[test]
fn contract_version_flags_are_parsed_idempotently() {
    let long = cli::parse_args(&["--version"]).unwrap();
    assert!(long.show_version);
    assert!(!long.show_help);

    let short = cli::parse_args(&["-V"]).unwrap();
    assert!(short.show_version);
    assert!(!short.show_help);

    let combined = cli::parse_args(&["--version", "-V", "--status", "--once"]).unwrap();
    assert!(combined.show_version);
    assert!(combined.show_status);
    assert!(combined.run_once);
}
