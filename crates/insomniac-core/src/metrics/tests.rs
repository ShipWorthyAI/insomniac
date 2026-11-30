use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use super::*;

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

fn test_home(name: &str) -> PathBuf {
    let id = NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "insomniac-metrics-{name}-{}-{id}",
        std::process::id()
    ))
}

fn path_from_home(home: PathBuf) -> PathBuf {
    metrics_file_path_from_home(Some(OsString::from(home))).unwrap()
}

#[test]
fn load_returns_defaults_when_metrics_file_is_missing() {
    let home = test_home("missing");
    let path = path_from_home(home.clone());

    let metrics = load_from_path(&path);

    assert_eq!(metrics, Metrics::default());

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn load_returns_defaults_when_metrics_file_is_corrupt() {
    let home = test_home("corrupt");
    let path = path_from_home(home.clone());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{not json").unwrap();

    let metrics = load_from_path(&path);

    assert_eq!(metrics, Metrics::default());

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn load_returns_defaults_when_metrics_file_is_oversized() {
    let home = test_home("oversized");
    let path = path_from_home(home.clone());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, vec![b' '; MAX_METRICS_JSON_BYTES + 1]).unwrap();

    let metrics = load_from_path(&path);

    assert_eq!(metrics, Metrics::default());

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn save_and_load_round_trip_metrics() {
    let home = test_home("round-trip");
    let path = path_from_home(home.clone());
    let mut metrics = Metrics::default();
    metrics.record_session_start();
    metrics.record_blink();
    metrics.record_blink();

    save_to_path(&path, &metrics).unwrap();
    let loaded = load_from_path(&path);

    assert_eq!(loaded, metrics);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn record_session_start_to_path_increments_sessions_without_blinks() {
    let home = test_home("record-session");
    let path = path_from_home(home.clone());

    let metrics = record_session_start_to_path(&path).unwrap();

    assert_eq!(metrics.session_count, 1);
    assert_eq!(metrics.total_blinks, 0);
    assert_eq!(load_from_path(&path), metrics);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn record_blink_to_path_increments_total_blinks_without_sessions() {
    let home = test_home("record-blink");
    let path = path_from_home(home.clone());

    let metrics = record_blink_to_path(&path).unwrap();

    assert_eq!(metrics.session_count, 0);
    assert_eq!(metrics.total_blinks, 1);
    assert_eq!(load_from_path(&path), metrics);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn save_does_not_use_fixed_temp_path_when_saving_repeatedly() {
    let home = test_home("repeated-save");
    let path = path_from_home(home.clone());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let fixed_temp_path = path.with_extension("json.tmp");
    std::fs::write(&fixed_temp_path, "sentinel").unwrap();

    save_to_path(
        &path,
        &Metrics {
            schema_version: SCHEMA_VERSION,
            total_blinks: 1,
            session_count: 1,
        },
    )
    .unwrap();
    save_to_path(
        &path,
        &Metrics {
            schema_version: SCHEMA_VERSION,
            total_blinks: 2,
            session_count: 1,
        },
    )
    .unwrap();

    assert_eq!(
        std::fs::read_to_string(&fixed_temp_path).unwrap(),
        "sentinel"
    );
    assert_eq!(load_from_path(&path).total_blinks, 2);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn save_handles_concurrent_writers_without_temp_path_collisions() {
    let home = test_home("concurrent-save");
    let path = path_from_home(home.clone());
    let writes: Vec<_> = (0..8)
        .map(|blink_count| {
            let path = path.clone();
            thread::spawn(move || {
                save_to_path(
                    &path,
                    &Metrics {
                        schema_version: SCHEMA_VERSION,
                        total_blinks: blink_count,
                        session_count: 1,
                    },
                )
            })
        })
        .collect();

    for write in writes {
        write.join().unwrap().unwrap();
    }

    let metrics = load_from_path(&path);
    assert_eq!(metrics.schema_version, SCHEMA_VERSION);
    assert!(metrics.total_blinks < 8);
    assert_eq!(metrics.session_count, 1);

    let parent = path.parent().unwrap();
    let leftover_temp_files: Vec<_> = std::fs::read_dir(parent)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftover_temp_files.is_empty());

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn load_ignores_forward_compatible_unknown_fields() {
    let home = test_home("unknown-field");
    let path = path_from_home(home.clone());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"{"schema_version":7,"total_blinks":9,"session_count":3,"future":true}"#,
    )
    .unwrap();

    let metrics = load_from_path(&path);

    assert_eq!(metrics.schema_version, 7);
    assert_eq!(metrics.total_blinks, 9);
    assert_eq!(metrics.session_count, 3);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn load_fills_missing_schema_version_from_current_default() {
    let home = test_home("missing-schema-version");
    let path = path_from_home(home.clone());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, r#"{"total_blinks":4,"session_count":2}"#).unwrap();

    let metrics = load_from_path(&path);

    assert_eq!(metrics.schema_version, SCHEMA_VERSION);
    assert_eq!(metrics.total_blinks, 4);
    assert_eq!(metrics.session_count, 2);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn average_blinks_per_session_handles_zero_and_nonzero_sessions() {
    let empty = Metrics::default();
    let populated = Metrics {
        schema_version: SCHEMA_VERSION,
        total_blinks: 5,
        session_count: 2,
    };

    assert_eq!(empty.average_blinks_per_session(), 0.0);
    assert_eq!(populated.average_blinks_per_session(), 2.5);
}
