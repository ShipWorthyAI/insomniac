use std::sync::Mutex;
use std::time::Instant;

use insomniac_core::metrics::{self, Metrics};

pub(super) fn record_session_start(
    session_started_at: Option<Instant>,
    metrics: &Mutex<Metrics>,
) -> Result<(), &'static str> {
    let _ =
        record_session_start_snapshot(session_started_at, metrics, metrics::record_session_start)?;
    Ok(())
}

fn record_session_start_snapshot(
    session_started_at: Option<Instant>,
    metrics: &Mutex<Metrics>,
    persist_session_start: impl FnOnce() -> std::io::Result<Metrics>,
) -> Result<Option<Metrics>, &'static str> {
    if session_started_at.is_some() {
        return Ok(None);
    }

    let snapshot = match persist_session_start() {
        Ok(snapshot) => snapshot,
        Err(err) => {
            log::error!("failed to persist session metrics: {err}");
            return Ok(None);
        }
    };

    let mut guard = metrics.lock().map_err(|_| "metrics lock poisoned")?;
    *guard = snapshot.clone();
    Ok(Some(snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    fn test_metrics_path(name: &str) -> (PathBuf, PathBuf) {
        let id = NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!(
            "insomniac-menubar-session-metrics-{name}-{}-{id}",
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
    fn session_start_metrics_increment_for_new_session_but_not_config_restart() {
        let metrics = Mutex::new(Metrics::default());
        let restarted_session = Some(Instant::now());

        let new_session_snapshot = record_session_start_snapshot(None, &metrics, || {
            let mut snapshot = metrics.lock().unwrap().clone();
            snapshot.record_session_start();
            Ok(snapshot)
        })
        .expect("new session should lock metrics")
        .expect("new session should produce a metrics snapshot");
        let restart_snapshot = record_session_start_snapshot(restarted_session, &metrics, || {
            panic!("config restart should not persist a new session")
        })
        .expect("config restart should not need metrics mutation");

        assert_eq!(new_session_snapshot.session_count, 1);
        assert!(restart_snapshot.is_none());
        assert_eq!(metrics.lock().unwrap().session_count, 1);
    }

    #[test]
    fn session_start_preserves_external_metrics_update_from_disk() {
        let (home, path) = test_metrics_path("external-session");
        let stale_app_state_metrics = Mutex::new(Metrics {
            schema_version: metrics::SCHEMA_VERSION,
            total_blinks: 1,
            session_count: 1,
        });
        write_metrics(&path, 8, 3);

        let snapshot = record_session_start_snapshot(None, &stale_app_state_metrics, || {
            metrics::record_session_start_to_path(&path)
        })
        .expect("new session should lock metrics")
        .expect("new session should produce a metrics snapshot");

        assert_eq!(snapshot.total_blinks, 8);
        assert_eq!(snapshot.session_count, 4);
        assert_eq!(*stale_app_state_metrics.lock().unwrap(), snapshot);
        assert_metrics_file(&path, 8, 4);

        let _ = std::fs::remove_dir_all(home);
    }
}
