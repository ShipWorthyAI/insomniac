use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::engine_lifecycle::{apply_worker_engine_exit_status, cleanup_worker_engine_resources};
use super::*;

#[derive(Clone)]
struct FakePowerAssertions {
    state: Arc<Mutex<FakePowerState>>,
}

impl FakePowerAssertions {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(FakePowerState {
                next_id: 10,
                acquired_assertions: Vec::new(),
                released_ids: Vec::new(),
            })),
        }
    }
}

struct FakePowerState {
    next_id: u32,
    acquired_assertions: Vec<(String, String)>,
    released_ids: Vec<keep_awake::PowerAssertionId>,
}

impl keep_awake::PowerAssertionApi for FakePowerAssertions {
    fn acquire(
        &self,
        assertion_type: &str,
        name: &str,
    ) -> Result<keep_awake::PowerAssertionId, keep_awake::PowerAssertionError> {
        let mut state = self.state.lock().expect("fake power state should lock");
        state
            .acquired_assertions
            .push((assertion_type.to_string(), name.to_string()));
        let id = keep_awake::PowerAssertionId(state.next_id);
        state.next_id += 1;
        Ok(id)
    }

    fn release(
        &self,
        id: keep_awake::PowerAssertionId,
    ) -> Result<(), keep_awake::PowerAssertionError> {
        self.state
            .lock()
            .expect("fake power state should lock")
            .released_ids
            .push(id);
        Ok(())
    }
}

#[test]
fn worker_stopped_cleanup_releases_keep_awake_and_stops_ticker() {
    // Given
    let api = FakePowerAssertions::new();
    let keep_awake = Mutex::new(keep_awake::SystemIdleKeepAwake::new_for_test(api.clone()));
    let cfg = active_config();
    keep_awake::start_for_config(&keep_awake, &cfg).expect("keep-awake should start");
    let ticker = started_test_ticker();

    // When
    cleanup_worker_engine_resources(&keep_awake, &ticker);

    // Then
    assert_eq!(
        api.state
            .lock()
            .expect("fake power state should lock")
            .released_ids,
        [keep_awake::PowerAssertionId(10)]
    );
    assert!(!ticker.lock().expect("ticker should lock").is_running());
}

#[test]
fn worker_error_cleanup_releases_keep_awake_stops_ticker_and_records_error() {
    // Given
    let api = FakePowerAssertions::new();
    let keep_awake = Mutex::new(keep_awake::SystemIdleKeepAwake::new_for_test(api.clone()));
    let cfg = active_config();
    keep_awake::start_for_config(&keep_awake, &cfg).expect("keep-awake should start");
    let ticker = started_test_ticker();
    let status_display = StatusDisplay::new();
    status_display.set_running_since(Duration::from_secs(60), Instant::now());

    // When
    cleanup_worker_engine_resources(&keep_awake, &ticker);
    apply_worker_engine_exit_status(
        &status_display,
        WorkerEngineExit::Error("simulated worker failure".to_string()),
    );

    // Then
    assert_eq!(
        api.state
            .lock()
            .expect("fake power state should lock")
            .released_ids,
        [keep_awake::PowerAssertionId(10)]
    );
    assert!(!ticker.lock().expect("ticker should lock").is_running());
    let labels = status_display.row_labels();
    assert_eq!(labels.visibility, status::StatusRowVisibility::RunningOnly);
    assert_eq!(labels.running_for, "Error: simulated worker failure");
    assert_eq!(labels.blinking_in, "");
}

fn active_config() -> Config {
    let mut cfg = config::defaults();
    cfg.dry_run = false;
    cfg
}

fn started_test_ticker() -> Mutex<CountdownTicker> {
    let mut ticker = CountdownTicker::new();
    ticker.start_for_test(|| {});
    assert!(ticker.is_running());
    Mutex::new(ticker)
}
