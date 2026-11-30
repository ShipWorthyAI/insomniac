use crate::blink::{MouseApi, Point, Rect};
use crate::config;

mod contract;
mod integration;
mod once;

pub(super) struct IntegrationMouse {
    pub(super) position: Point,
    pub(super) move_calls: usize,
    pub(super) bounds: Rect,
}

impl MouseApi for IntegrationMouse {
    fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>> {
        Ok(self.position)
    }

    fn move_to(&mut self, _point: Point) -> Result<(), Box<dyn std::error::Error>> {
        self.move_calls += 1;
        Ok(())
    }

    fn get_bounds(&self, _point: Point) -> Rect {
        self.bounds
    }
}

pub(super) fn merge_config_from_file_and_cli(
    file_body: &str,
    format: config::Format,
    cli_args: &[&str],
) -> config::Config {
    let mut cfg = config::apply_overrides(
        config::defaults(),
        config::load_overrides_from_slice(format, file_body).unwrap(),
    );
    let options = crate::cli::parse_args(cli_args).unwrap();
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
    config::validate(&cfg).unwrap();
    cfg
}

pub(super) fn format_dry_run_log(result: &insomniac_core::blink::BlinkResult) -> String {
    format!(
        "Dry run: would blink cursor by ({},{}) px",
        result.offset.dx, result.offset.dy
    )
}

pub(super) fn format_startup_log(cfg: &config::Config) -> String {
    format!(
        "Starting insomniac (interval={}m dry_run={} verbose={})",
        cfg.interval_minutes, cfg.dry_run, cfg.verbose
    )
}
