use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static NEXT_TEST_HOME: AtomicU64 = AtomicU64::new(0);

fn test_home(name: &str) -> PathBuf {
    let id = NEXT_TEST_HOME.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "insomniac-cli-status-{name}-{}-{id}",
        std::process::id()
    ))
}

fn metrics_path(home: &std::path::Path) -> PathBuf {
    home.join("Library/Application Support/insomniac/metrics.json")
}

fn assert_metrics_file(path: &std::path::Path, total_blinks: u64, session_count: u64) {
    let metrics = std::fs::read_to_string(path).unwrap();
    assert!(
        metrics.contains(&format!("\"total_blinks\": {total_blinks}")),
        "{metrics}"
    );
    assert!(
        metrics.contains(&format!("\"session_count\": {session_count}")),
        "{metrics}"
    );
}

fn wait_for_metrics_file(path: &std::path::Path) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    panic!("metrics file was not written at {}", path.display());
}

#[test]
fn status_reports_metrics_from_shared_metrics_file() {
    let home = test_home("populated");
    let path = metrics_path(&home);
    std::fs::create_dir_all(path.parent().expect("metrics path has parent")).unwrap();
    std::fs::write(
        &path,
        r#"{"schema_version":1,"total_blinks":5,"session_count":2}"#,
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .arg("--status")
        .env("HOME", &home)
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("total_blinks: 5\n"), "{stdout}");
    assert!(stdout.contains("sessions: 2\n"), "{stdout}");
    assert!(
        stdout.contains("avg_blinks_per_session: 2.50\n"),
        "{stdout}"
    );

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn status_does_not_create_cli_session_metrics() {
    let home = test_home("status-read-only");
    let path = metrics_path(&home);

    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .arg("--status")
        .env("HOME", &home)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(!path.exists(), "status should not write {}", path.display());

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn once_dry_run_records_session_without_blink_metrics() {
    let home = test_home("once-dry-run");
    let path = metrics_path(&home);

    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .args(["--once", "--dry-run"])
        .env("HOME", &home)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_metrics_file(&path, 0, 1);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn dry_run_loop_records_one_session_without_blink_metrics() {
    let home = test_home("loop-dry-run");
    let path = metrics_path(&home);
    let mut child = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .args(["--dry-run", "--interval", "1"])
        .env("HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    wait_for_metrics_file(&path);
    child.kill().unwrap();
    let _ = child.wait();

    assert_metrics_file(&path, 0, 1);

    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn status_reports_zero_metrics_when_metrics_file_is_missing() {
    let home = test_home("missing");

    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .arg("--status")
        .env("HOME", &home)
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("total_blinks: 0\n"), "{stdout}");
    assert!(stdout.contains("sessions: 0\n"), "{stdout}");
    assert!(
        stdout.contains("avg_blinks_per_session: 0.00\n"),
        "{stdout}"
    );

    let _ = std::fs::remove_dir_all(home);
}
