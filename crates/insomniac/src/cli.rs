use crate::config;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOptions {
    pub interval_minutes: Option<u32>,
    pub dry_run: Option<bool>,
    pub verbose: Option<bool>,
    pub config_path: Option<String>,
    pub idle_threshold_seconds: Option<u32>,
    pub schedule_start: Option<String>,
    pub schedule_end: Option<String>,
    pub schedule_weekdays: Option<String>,
    pub show_help: bool,
    pub show_version: bool,
    pub run_once: bool,
    pub show_status: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    UnknownArgument,
    MissingValue,
    InvalidValue,
}

impl ParseError {
    pub fn name(self) -> &'static str {
        match self {
            Self::UnknownArgument => "UnknownArgument",
            Self::MissingValue => "MissingValue",
            Self::InvalidValue => "InvalidValue",
        }
    }
}

pub fn parse_args(args: &[&str]) -> Result<CliOptions, ParseError> {
    let mut options = CliOptions {
        interval_minutes: None,
        dry_run: None,
        verbose: None,
        config_path: None,
        idle_threshold_seconds: None,
        schedule_start: None,
        schedule_end: None,
        schedule_weekdays: None,
        show_help: false,
        show_version: false,
        run_once: false,
        show_status: false,
    };

    let mut index = 0;
    while index < args.len() {
        let arg = args[index];
        match arg {
            "--help" | "-h" => {
                options.show_help = true;
            }
            "--version" | "-V" => {
                options.show_version = true;
            }
            "--dry-run" => {
                options.dry_run = Some(true);
            }
            "--verbose" => {
                options.verbose = Some(true);
            }
            "--once" => {
                options.run_once = true;
            }
            "--status" => {
                options.show_status = true;
            }
            "--interval" => {
                index += 1;
                if index >= args.len() {
                    return Err(ParseError::MissingValue);
                }
                options.interval_minutes = Some(parse_interval(args[index])?);
            }
            arg if arg.starts_with("--interval=") => {
                options.interval_minutes = Some(parse_interval(&arg["--interval=".len()..])?);
            }
            "--config" => {
                index += 1;
                if index >= args.len() {
                    return Err(ParseError::MissingValue);
                }
                options.config_path = Some(args[index].to_string());
            }
            arg if arg.starts_with("--config=") => {
                options.config_path = Some(arg["--config=".len()..].to_string());
            }
            "--idle-threshold" => {
                index += 1;
                if index >= args.len() {
                    return Err(ParseError::MissingValue);
                }
                options.idle_threshold_seconds = Some(parse_idle_threshold(args[index])?);
            }
            arg if arg.starts_with("--idle-threshold=") => {
                options.idle_threshold_seconds =
                    Some(parse_idle_threshold(&arg["--idle-threshold=".len()..])?);
            }
            "--schedule-start" => {
                index += 1;
                if index >= args.len() {
                    return Err(ParseError::MissingValue);
                }
                options.schedule_start = Some(args[index].to_string());
            }
            arg if arg.starts_with("--schedule-start=") => {
                options.schedule_start = Some(arg["--schedule-start=".len()..].to_string());
            }
            "--schedule-end" => {
                index += 1;
                if index >= args.len() {
                    return Err(ParseError::MissingValue);
                }
                options.schedule_end = Some(args[index].to_string());
            }
            arg if arg.starts_with("--schedule-end=") => {
                options.schedule_end = Some(arg["--schedule-end=".len()..].to_string());
            }
            "--schedule-weekdays" => {
                index += 1;
                if index >= args.len() {
                    return Err(ParseError::MissingValue);
                }
                options.schedule_weekdays = Some(args[index].to_string());
            }
            arg if arg.starts_with("--schedule-weekdays=") => {
                options.schedule_weekdays = Some(arg["--schedule-weekdays=".len()..].to_string());
            }
            _ => return Err(ParseError::UnknownArgument),
        }
        index += 1;
    }

    Ok(options)
}

fn parse_idle_threshold(value: &str) -> Result<u32, ParseError> {
    parse_interval(value)
}

fn parse_interval(value: &str) -> Result<u32, ParseError> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::InvalidValue);
    }
    let parsed: u32 = value.parse().map_err(|_| ParseError::InvalidValue)?;
    if parsed > config::MAX_INTERVAL_MINUTES {
        return Err(ParseError::InvalidValue);
    }
    Ok(parsed)
}

pub fn format_parse_error(err: ParseError) -> String {
    format!("Error: {}\n{}", err.name(), HELP_TEXT)
}

pub const HELP_TEXT: &str = "\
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cli_args() {
        let args = [
            "--interval",
            "5",
            "--dry-run",
            "--verbose",
            "--config",
            "config.json",
        ];
        let options = parse_args(&args).unwrap();
        assert_eq!(options.interval_minutes, Some(5));
        assert_eq!(options.dry_run, Some(true));
        assert_eq!(options.verbose, Some(true));
        assert_eq!(options.config_path.as_deref(), Some("config.json"));
    }

    #[test]
    fn parse_help_flags() {
        let long = ["--help"];
        let long_opts = parse_args(&long).unwrap();
        assert!(long_opts.show_help);
        assert!(!long_opts.show_version);

        let short = ["-h"];
        let short_opts = parse_args(&short).unwrap();
        assert!(short_opts.show_help);
        assert!(!short_opts.show_version);
    }

    #[test]
    fn parse_version_flags() {
        let long = ["--version"];
        let long_opts = parse_args(&long).unwrap();
        assert!(long_opts.show_version);
        assert!(!long_opts.show_help);

        let short = ["-V"];
        let short_opts = parse_args(&short).unwrap();
        assert!(short_opts.show_version);
        assert!(!short_opts.show_help);

        let repeated = ["--version", "-V"];
        let repeated_opts = parse_args(&repeated).unwrap();
        assert!(repeated_opts.show_version);
    }

    #[test]
    fn reject_unknown_arguments() {
        let args = ["--not-a-flag"];
        assert_eq!(parse_args(&args), Err(ParseError::UnknownArgument));
    }

    #[test]
    fn reject_missing_interval_value() {
        let args = ["--interval"];
        assert_eq!(parse_args(&args), Err(ParseError::MissingValue));
    }

    #[test]
    fn reject_overflow_sized_cli_interval() {
        let overflow = (config::MAX_INTERVAL_MINUTES + 1).to_string();
        let args = ["--interval", overflow.as_str()];
        assert_eq!(parse_args(&args), Err(ParseError::InvalidValue));
    }

    #[test]
    fn reject_invalid_interval_digit_grammar() {
        for value in ["1_000", "1__0", "+5", " 5", "5 ", ""] {
            let args = ["--interval", value];
            assert_eq!(
                parse_args(&args),
                Err(ParseError::InvalidValue),
                "value: {value}"
            );

            let eq_arg = format!("--interval={value}");
            let eq_args = [eq_arg.as_str()];
            assert_eq!(
                parse_args(&eq_args),
                Err(ParseError::InvalidValue),
                "value: {value}"
            );
        }
    }

    #[test]
    fn parse_plain_digit_cli_interval() {
        let args = ["--interval", "1000"];
        let options = parse_args(&args).unwrap();
        assert_eq!(options.interval_minutes, Some(1000));
    }

    #[test]
    fn parse_once_flag() {
        let options = parse_args(&["--once"]).unwrap();
        assert!(options.run_once);
        assert!(!options.show_status);
    }

    #[test]
    fn parse_status_flag() {
        let options = parse_args(&["--status"]).unwrap();
        assert!(options.show_status);
        assert!(!options.run_once);
    }

    #[test]
    fn parse_idle_threshold_flag() {
        let options = parse_args(&["--idle-threshold", "60"]).unwrap();
        assert_eq!(options.idle_threshold_seconds, Some(60));

        let eq = parse_args(&["--idle-threshold=90"]).unwrap();
        assert_eq!(eq.idle_threshold_seconds, Some(90));
    }
}
