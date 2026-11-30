use std::sync::{Arc, Mutex};
use std::time::Duration;

use insomniac_core::config::Config;
use insomniac_core::engine::{EngineEvent, EventSink};
use insomniac_core::metrics::{self, Metrics};
use insomniac_core::runtime_status;
use tauri::AppHandle;

use super::engine_generation::EngineGeneration;
use super::status::StatusDisplay;
use super::{AppState, WorkerEngineExit};

pub(super) struct TrayEventSink {
    pub(super) app: AppHandle,
    pub(super) status_display: Arc<StatusDisplay>,
    pub(super) metrics: Arc<Mutex<Metrics>>,
    pub(super) cfg: Config,
    pub(super) interval: Duration,
    pub(super) generation: EngineGeneration,
}

#[derive(Clone, Copy)]
enum BlinkCycleKind {
    LiveMove,
    DryRun,
}

impl EventSink for TrayEventSink {
    fn on_event(&mut self, event: EngineEvent) {
        match event {
            EngineEvent::Blinked(_) => {
                self.record_blink_counters(BlinkCycleKind::LiveMove);
                self.handle_blink_cycle();
            }
            EngineEvent::DryRun(_) => {
                self.record_blink_counters(BlinkCycleKind::DryRun);
                self.handle_blink_cycle();
            }
            EngineEvent::Error(message) => {
                let fallback_message = message.clone();
                if let Err(err) = AppState::request_cleanup_after_worker_engine_exit(
                    &self.app,
                    self.generation,
                    WorkerEngineExit::Error(message),
                ) {
                    log::error!("failed to clean up after engine error: {err}");
                    self.status_display.set_error(fallback_message);
                }
            }
            EngineEvent::Stopped => {
                if let Err(err) = AppState::request_cleanup_after_worker_engine_exit(
                    &self.app,
                    self.generation,
                    WorkerEngineExit::Stopped,
                ) {
                    log::error!("failed to clean up after engine stop: {err}");
                    self.status_display.set_stopped();
                }
            }
        }
    }
}

impl TrayEventSink {
    fn record_blink_counters(&self, kind: BlinkCycleKind) {
        match record_blink_counters(
            kind,
            &self.status_display,
            &self.metrics,
            metrics::record_blink,
        ) {
            Ok(_) => {}
            Err(message) => log::error!("{message}"),
        }
    }

    fn handle_blink_cycle(&self) {
        self.status_display.reset_countdown();
        let next_blink_at_ms =
            runtime_status::now_ms().saturating_add(self.interval.as_millis() as u64);
        let _ = runtime_status::write_status(&runtime_status::status_from_config(
            &self.cfg,
            next_blink_at_ms,
        ));
        let _ = AppState::request_start_tray_blink(&self.app);
        let _ = AppState::request_apply_ui_state(&self.app);
    }
}

fn record_blink_counters(
    kind: BlinkCycleKind,
    status_display: &StatusDisplay,
    metrics: &Mutex<Metrics>,
    persist_blink: impl FnOnce() -> std::io::Result<Metrics>,
) -> Result<Option<Metrics>, &'static str> {
    match kind {
        BlinkCycleKind::LiveMove => {
            status_display.record_blink();
            let snapshot = match persist_blink() {
                Ok(snapshot) => snapshot,
                Err(err) => {
                    log::error!("failed to persist blink metrics: {err}");
                    return Ok(None);
                }
            };

            let mut guard = metrics.lock().map_err(|_| "metrics lock poisoned")?;
            *guard = snapshot.clone();
            Ok(Some(snapshot))
        }
        BlinkCycleKind::DryRun => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};

    use insomniac_core::metrics::Metrics;

    use super::*;

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    fn test_metrics_path(name: &str) -> (PathBuf, PathBuf) {
        let id = NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!(
            "insomniac-menubar-blink-metrics-{name}-{}-{id}",
            std::process::id()
        ));
        let path = home.join("Library/Application Support/insomniac/metrics.json");
        (home, path)
    }

    fn write_metrics(path: &std::path::Path, total_blinks: u64, session_count: u64) {
        std::fs::create_dir_all(path.parent().expect("metrics path has parent")).unwrap();
        std::fs::write(
            path,
            format!(
                "{{\"schema_version\":{},\"total_blinks\":{total_blinks},\"session_count\":{session_count}}}",
                metrics::SCHEMA_VERSION
            ),
        )
        .unwrap();
    }

    fn assert_metrics_file(path: &std::path::Path, total_blinks: u64, session_count: u64) {
        let metrics_json = std::fs::read_to_string(path).unwrap();
        assert!(
            metrics_json.contains(&format!("\"total_blinks\": {total_blinks}"))
                || metrics_json.contains(&format!("\"total_blinks\":{total_blinks}")),
            "{metrics_json}"
        );
        assert!(
            metrics_json.contains(&format!("\"session_count\": {session_count}"))
                || metrics_json.contains(&format!("\"session_count\":{session_count}")),
            "{metrics_json}"
        );
    }

    #[test]
    fn live_blink_records_session_and_metrics_but_dry_run_does_not() {
        let status_display = StatusDisplay::new();
        let metrics = Mutex::new(Metrics::default());

        let live_snapshot =
            record_blink_counters(BlinkCycleKind::LiveMove, &status_display, &metrics, || {
                let mut snapshot = metrics.lock().unwrap().clone();
                snapshot.record_blink();
                Ok(snapshot)
            })
            .expect("live blink should lock metrics")
            .expect("live blink should produce a metrics snapshot");
        let dry_run_snapshot = record_blink_counters(
            BlinkCycleKind::DryRun,
            &status_display,
            &metrics,
            || -> std::io::Result<Metrics> { panic!("dry-run should not persist blink metrics") },
        )
        .expect("dry-run should lock metrics only if needed");

        assert!(dry_run_snapshot.is_none());
        assert_eq!(status_display.session_blinks(), 1);
        assert_eq!(live_snapshot.total_blinks, 1);
        assert_eq!(metrics.lock().unwrap().total_blinks, 1);
    }

    #[test]
    fn live_blink_preserves_external_metrics_update_from_disk() {
        let (home, path) = test_metrics_path("external-blink");
        let status_display = StatusDisplay::new();
        let stale_app_state_metrics = Mutex::new(Metrics {
            schema_version: metrics::SCHEMA_VERSION,
            total_blinks: 1,
            session_count: 1,
        });
        write_metrics(&path, 8, 3);

        let snapshot = record_blink_counters(
            BlinkCycleKind::LiveMove,
            &status_display,
            &stale_app_state_metrics,
            || metrics::record_blink_to_path(&path),
        )
        .expect("live blink should lock metrics")
        .expect("live blink should produce a metrics snapshot");

        assert_eq!(status_display.session_blinks(), 1);
        assert_eq!(snapshot.total_blinks, 9);
        assert_eq!(snapshot.session_count, 3);
        assert_eq!(*stale_app_state_metrics.lock().unwrap(), snapshot);
        assert_metrics_file(&path, 9, 3);

        let dry_run_snapshot = record_blink_counters(
            BlinkCycleKind::DryRun,
            &status_display,
            &stale_app_state_metrics,
            || -> std::io::Result<Metrics> { panic!("dry-run should not persist blink metrics") },
        )
        .expect("dry-run should not persist blink metrics");

        assert!(dry_run_snapshot.is_none());
        assert_eq!(status_display.session_blinks(), 1);
        assert_metrics_file(&path, 9, 3);

        let _ = std::fs::remove_dir_all(home);
    }
}
