use std::env;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use insomniac::cli::{self, ParseError};
use insomniac::config::{self, ConfigError};
use insomniac::log::{self, Logger};
use insomniac::signal;
use insomniac::usage_metrics;
use insomniac_core::blink;
use insomniac_core::engine::{Engine, EngineConfig, EngineEvent, EventSink};
use insomniac_core::idle::SystemIdle;
use insomniac_core::runtime_status;
use rand::SeedableRng;
use rand::rngs::StdRng;

#[cfg(target_os = "macos")]
use insomniac::mouse::SystemMouse;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(1),
    }
}

fn run() -> Result<(), RunError> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = raw_args.iter().map(String::as_str).collect();

    let options = cli::parse_args(&args).map_err(|err| {
        print_cli_error(err);
        RunError::Cli
    })?;

    if options.show_help {
        print!("{}", cli::HELP_TEXT);
        return Ok(());
    }

    if options.show_version {
        println!("insomniac {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if options.show_status {
        return print_status(&options);
    }

    let mut cfg = config::defaults();
    if let Some(path) = &options.config_path {
        let overrides = config::load_overrides_from_path(path).map_err(|err| {
            print_config_error(&err);
            RunError::Config
        })?;
        cfg = config::apply_overrides(cfg, overrides);
    }

    cfg = config::apply_overrides(
        cfg,
        config::Overrides {
            interval_minutes: options.interval_minutes,
            dry_run: options.dry_run,
            verbose: options.verbose,
            allow_display_sleep: None,
            idle_threshold_seconds: options.idle_threshold_seconds,
            schedule_start: options.schedule_start.clone(),
            schedule_end: options.schedule_end.clone(),
            schedule_weekdays: options.schedule_weekdays.clone(),
        },
    );

    let engine_cfg = EngineConfig::from_config(&cfg).map_err(|err| {
        print_validation_error(&err);
        RunError::Config
    })?;

    let verbose = cfg.verbose;
    let use_color = log::stderr_is_tty();
    let logger = Logger::new(verbose, use_color);

    #[cfg(target_os = "macos")]
    let mut mouse = SystemMouse::new();
    #[cfg(not(target_os = "macos"))]
    compile_error!("insomniac requires macOS");

    if options.run_once {
        // CLI contract §13: once mode performs one cycle immediately; schedule and
        // idle gating (engine::cycle_gates_allow) apply only to the main loop.
        logger.info(&format!(
            "Starting insomniac (interval={}m dry_run={} verbose={} once=true)",
            cfg.interval_minutes, cfg.dry_run, cfg.verbose
        ));
        usage_metrics::record_session_start(&logger);
        let mut rng = StdRng::seed_from_u64(seed_from_time());
        let result = blink::perform(&mut mouse, &mut rng, cfg.dry_run).map_err(|err| {
            eprintln!("Error: {err}");
            RunError::Runtime
        })?;
        log_blink_result(&logger, &result);
        usage_metrics::record_blink_result(&logger, &result);
        return Ok(());
    }

    logger.info(&format!(
        "Starting insomniac (interval={}m dry_run={} verbose={})",
        cfg.interval_minutes, cfg.dry_run, cfg.verbose
    ));

    signal::install().map_err(|_| {
        eprintln!("Error: SignalInstallFailed");
        RunError::Signal
    })?;

    usage_metrics::record_session_start(&logger);
    write_runtime_status(&cfg, engine_cfg.interval_ns);

    let runtime_error = Arc::new(AtomicBool::new(false));
    let sink = CliEventSink {
        logger,
        runtime_error: Arc::clone(&runtime_error),
        cfg,
        interval_ns: engine_cfg.interval_ns,
    };

    let handle = Engine::spawn(engine_cfg, mouse, SystemIdle::new(), seed_from_time(), sink);

    while handle.is_running() && !signal::stop_requested() {
        thread::sleep(Duration::from_secs(1));
    }

    if handle.is_running() {
        handle.stop();
    }
    handle.join();

    let _ = runtime_status::clear_status();

    if runtime_error.load(Ordering::SeqCst) {
        return Err(RunError::Runtime);
    }

    Logger::new(verbose, use_color).info("Shutting down.");
    Ok(())
}

fn log_blink_result(logger: &Logger, result: &blink::BlinkResult) {
    if result.did_move {
        logger.info(&format!(
            "Blinked cursor by ({},{}) px",
            result.offset.dx, result.offset.dy
        ));
    } else {
        logger.info(&format!(
            "Dry run: would blink cursor by ({},{}) px",
            result.offset.dx, result.offset.dy
        ));
    }
    logger.debug(&format!(
        "Cursor from ({:.2},{:.2}) to ({:.2},{:.2})",
        result.original.x, result.original.y, result.target.x, result.target.y
    ));
}

struct CliEventSink {
    logger: Logger,
    runtime_error: Arc<AtomicBool>,
    cfg: config::Config,
    interval_ns: u64,
}

impl EventSink for CliEventSink {
    fn on_event(&mut self, event: EngineEvent) {
        match event {
            EngineEvent::Blinked(result) => {
                log_blink_result(&self.logger, &result);
                usage_metrics::record_blink_result(&self.logger, &result);
                refresh_runtime_status(&self.cfg, self.interval_ns);
            }
            EngineEvent::DryRun(result) => {
                log_blink_result(&self.logger, &result);
                refresh_runtime_status(&self.cfg, self.interval_ns);
            }
            EngineEvent::Error(err) => {
                eprintln!("Error: {err}");
                self.runtime_error.store(true, Ordering::SeqCst);
            }
            EngineEvent::Stopped => {}
        }
    }
}

fn print_status(options: &cli::CliOptions) -> Result<(), RunError> {
    let cfg = resolve_config(options).map_err(|err| {
        print_config_error(&err);
        RunError::Config
    })?;
    for line in runtime_status::format_status_lines(&cfg) {
        println!("{line}");
    }
    Ok(())
}

fn write_runtime_status(cfg: &config::Config, interval_ns: u64) {
    let next_blink_at_ms = runtime_status::now_ms().saturating_add(interval_ns / 1_000_000);
    let status = runtime_status::status_from_config(cfg, next_blink_at_ms);
    let _ = runtime_status::write_status(&status);
}

fn refresh_runtime_status(cfg: &config::Config, interval_ns: u64) {
    write_runtime_status(cfg, interval_ns);
}

fn resolve_config(options: &cli::CliOptions) -> Result<config::Config, ConfigError> {
    let mut cfg = config::defaults();
    if let Some(path) = &options.config_path {
        let overrides = config::load_overrides_from_path(path)?;
        cfg = config::apply_overrides(cfg, overrides);
    }
    cfg = config::apply_overrides(
        cfg,
        config::Overrides {
            interval_minutes: options.interval_minutes,
            dry_run: options.dry_run,
            verbose: options.verbose,
            allow_display_sleep: None,
            idle_threshold_seconds: options.idle_threshold_seconds,
            schedule_start: options.schedule_start.clone(),
            schedule_end: options.schedule_end.clone(),
            schedule_weekdays: options.schedule_weekdays.clone(),
        },
    );
    config::validate(&cfg)?;
    Ok(cfg)
}

fn seed_from_time() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

fn print_cli_error(err: ParseError) {
    eprint!("{}", cli::format_parse_error(err));
}

fn print_config_error(err: &ConfigError) {
    match err {
        ConfigError::UnknownConfigKey(key) => {
            eprintln!("Error: UnknownConfigKey: {key}");
        }
        other => eprintln!("Error: {}", other.name()),
    }
}

fn print_validation_error(err: &ConfigError) {
    match err {
        ConfigError::InvalidInterval => {
            eprintln!(
                "Error: InvalidInterval: {}",
                config::format_invalid_interval_message()
            );
        }
        other => eprintln!("Error: {}", other.name()),
    }
}

#[derive(Debug)]
enum RunError {
    Cli,
    Config,
    Signal,
    Runtime,
}
