use std::ffi::OsString;
use std::io::{Error, ErrorKind};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::{config::Config, metrics};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeStatus {
    pub pid: u32,
    pub interval_minutes: u32,
    pub dry_run: bool,
    pub verbose: bool,
    pub next_blink_at_ms: u64,
}

fn status_file_path_from_home(home: Option<OsString>) -> std::io::Result<PathBuf> {
    let home = home.ok_or_else(|| Error::new(ErrorKind::NotFound, "HOME is not set"))?;
    Ok(PathBuf::from(home).join("Library/Application Support/insomniac/status.json"))
}

pub fn status_file_path() -> std::io::Result<PathBuf> {
    status_file_path_from_home(std::env::var_os("HOME"))
}

pub fn write_status(status: &RuntimeStatus) -> std::io::Result<()> {
    let path = status_file_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(status).map_err(std::io::Error::other)?;
    std::fs::write(path, json)
}

pub fn clear_status() -> std::io::Result<()> {
    let path = status_file_path()?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

pub fn read_status() -> Option<RuntimeStatus> {
    let path = status_file_path().ok()?;
    let data = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

pub fn is_process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // Signal 0 checks existence without sending a signal.
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub fn status_from_config(cfg: &Config, next_blink_at_ms: u64) -> RuntimeStatus {
    RuntimeStatus {
        pid: std::process::id(),
        interval_minutes: cfg.interval_minutes,
        dry_run: cfg.dry_run,
        verbose: cfg.verbose,
        next_blink_at_ms,
    }
}

pub fn next_blink_at_from_interval_ms(interval_minutes: u32) -> u64 {
    now_ms().saturating_add(u64::from(interval_minutes) * 60 * 1000)
}

pub fn format_next_blink_in(next_blink_at_ms: u64, now_ms: u64) -> Option<String> {
    let remaining_ms = next_blink_at_ms.saturating_sub(now_ms);
    if remaining_ms == 0 && next_blink_at_ms < now_ms {
        return None;
    }
    let total_secs = remaining_ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    Some(format!("{mins}:{secs:02}"))
}

/// Format status lines given a pre-resolved runtime status.
///
/// Accepts an `Option<RuntimeStatus>` so callers (including tests) can
/// exercise the "not running" path without reading the real status file.
pub fn format_status_lines_with_runtime(
    runtime: Option<RuntimeStatus>,
    cfg: &Config,
) -> Vec<String> {
    format_status_lines_with_runtime_and_metrics(runtime, cfg, &metrics::Metrics::default())
}

pub fn format_status_lines_with_runtime_and_metrics(
    runtime: Option<RuntimeStatus>,
    cfg: &Config,
    metrics: &metrics::Metrics,
) -> Vec<String> {
    let mut lines = Vec::new();

    if let Some(runtime) = runtime {
        lines.push("running: true".to_string());
        lines.push(format!("interval_minutes: {}", runtime.interval_minutes));
        lines.push(format!("dry_run: {}", runtime.dry_run));
        lines.push(format!("verbose: {}", runtime.verbose));
        if let Some(eta) = format_next_blink_in(runtime.next_blink_at_ms, now_ms()) {
            lines.push(format!("next_blink_in: {eta}"));
        }
        push_metric_lines(&mut lines, metrics);
        return lines;
    }

    lines.push("running: false".to_string());
    lines.push(format!("interval_minutes: {}", cfg.interval_minutes));
    lines.push(format!("dry_run: {}", cfg.dry_run));
    lines.push(format!("verbose: {}", cfg.verbose));
    push_metric_lines(&mut lines, metrics);
    lines
}

pub fn format_status_lines(cfg: &Config) -> Vec<String> {
    let runtime = read_status().filter(|status| is_process_alive(status.pid));
    let metrics = metrics::load();
    format_status_lines_with_runtime_and_metrics(runtime, cfg, &metrics)
}

fn push_metric_lines(lines: &mut Vec<String>, metrics: &metrics::Metrics) {
    lines.push(format!("total_blinks: {}", metrics.total_blinks));
    lines.push(format!("sessions: {}", metrics.session_count));
    lines.push(format!(
        "avg_blinks_per_session: {:.2}",
        metrics.average_blinks_per_session()
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_next_blink_in_zero_pads_seconds() {
        let now = 1_000_000;
        assert_eq!(
            format_next_blink_in(now + 125_000, now),
            Some("2:05".to_string())
        );
    }

    #[test]
    fn format_status_lines_when_no_runtime_file() {
        let cfg = Config {
            interval_minutes: 5,
            dry_run: true,
            verbose: false,
            allow_display_sleep: true,
            idle_threshold_seconds: 0,
            schedule_start: None,
            schedule_end: None,
            schedule_weekdays: None,
        };
        // Use the hermetic helper so this test never reads the real status file.
        let lines = format_status_lines_with_runtime(None, &cfg);
        assert_eq!(lines[0], "running: false");
        assert!(lines.iter().any(|line| line == "interval_minutes: 5"));
    }

    #[test]
    fn format_status_lines_renders_zero_metrics() {
        let cfg = Config {
            interval_minutes: 5,
            dry_run: true,
            verbose: false,
            allow_display_sleep: true,
            idle_threshold_seconds: 0,
            schedule_start: None,
            schedule_end: None,
            schedule_weekdays: None,
        };

        let lines = format_status_lines_with_runtime_and_metrics(
            None,
            &cfg,
            &crate::metrics::Metrics::default(),
        );

        assert!(lines.iter().any(|line| line == "total_blinks: 0"));
        assert!(lines.iter().any(|line| line == "sessions: 0"));
        assert!(
            lines
                .iter()
                .any(|line| line == "avg_blinks_per_session: 0.00")
        );
    }

    #[test]
    fn status_file_path_errors_when_home_is_missing() {
        let err = status_file_path_from_home(None).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);
    }
}
