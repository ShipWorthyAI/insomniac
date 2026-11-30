use std::cell::RefCell;
use std::rc::Rc;

use super::*;

#[derive(Clone)]
struct FakePowerAssertions {
    state: Rc<RefCell<FakePowerState>>,
}

impl FakePowerAssertions {
    fn new() -> Self {
        Self {
            state: Rc::new(RefCell::new(FakePowerState {
                next_id: 10,
                acquire_result: Ok(()),
                release_result: Ok(()),
                acquired_assertions: Vec::new(),
                released_ids: Vec::new(),
            })),
        }
    }
}

struct FakePowerState {
    next_id: u32,
    acquire_result: Result<(), PowerAssertionError>,
    release_result: Result<(), PowerAssertionError>,
    acquired_assertions: Vec<(String, String)>,
    released_ids: Vec<PowerAssertionId>,
}

impl PowerAssertionApi for FakePowerAssertions {
    fn acquire(
        &self,
        assertion_type: &str,
        name: &str,
    ) -> Result<PowerAssertionId, PowerAssertionError> {
        let mut state = self.state.borrow_mut();
        state
            .acquired_assertions
            .push((assertion_type.to_string(), name.to_string()));
        state.acquire_result?;
        let id = PowerAssertionId(state.next_id);
        state.next_id += 1;
        Ok(id)
    }

    fn release(&self, id: PowerAssertionId) -> Result<(), PowerAssertionError> {
        let mut state = self.state.borrow_mut();
        state.released_ids.push(id);
        state.release_result
    }
}

#[test]
fn uses_system_idle_assertion_type() {
    assert_eq!(SYSTEM_IDLE_ASSERTION_TYPE, "PreventUserIdleSystemSleep");
}

#[test]
fn uses_display_idle_assertion_type() {
    assert_eq!(DISPLAY_IDLE_ASSERTION_TYPE, "PreventUserIdleDisplaySleep");
}

#[test]
fn acquires_system_idle_assertion_when_display_sleep_allowed() {
    // Given
    let api = FakePowerAssertions::new();
    let mut keep_awake = KeepAwake::new(api.clone());

    // When
    keep_awake.start(false, true).unwrap();

    // Then
    let state = api.state.borrow();
    assert_eq!(
        state.acquired_assertions,
        [(
            SYSTEM_IDLE_ASSERTION_TYPE.to_string(),
            ASSERTION_NAME.to_string()
        )]
    );
    assert!(state.released_ids.is_empty());
}

#[test]
fn acquires_display_idle_assertion_when_display_sleep_disallowed() {
    // Given
    let api = FakePowerAssertions::new();
    let mut keep_awake = KeepAwake::new(api.clone());

    // When
    keep_awake.start(false, false).unwrap();

    // Then
    let state = api.state.borrow();
    assert_eq!(
        state.acquired_assertions,
        [(
            DISPLAY_IDLE_ASSERTION_TYPE.to_string(),
            ASSERTION_NAME.to_string()
        )]
    );
    assert!(state.released_ids.is_empty());
}

#[test]
fn skips_assertion_when_dry_run() {
    // Given
    let api = FakePowerAssertions::new();
    let mut keep_awake = KeepAwake::new(api.clone());

    // When
    keep_awake.start(true, false).unwrap();

    // Then
    let state = api.state.borrow();
    assert!(state.acquired_assertions.is_empty());
    assert!(state.released_ids.is_empty());
}

#[test]
fn releases_system_idle_assertion_when_stopped() {
    // Given
    let api = FakePowerAssertions::new();
    let mut keep_awake = KeepAwake::new(api.clone());
    keep_awake.start(false, true).unwrap();

    // When
    keep_awake.stop();

    // Then
    let state = api.state.borrow();
    assert_eq!(state.released_ids, [PowerAssertionId(10)]);
}

#[test]
fn replaces_existing_assertion_when_started_again() {
    // Given
    let api = FakePowerAssertions::new();
    let mut keep_awake = KeepAwake::new(api.clone());
    keep_awake.start(false, true).unwrap();

    // When
    keep_awake.start(false, false).unwrap();

    // Then
    let state = api.state.borrow();
    assert_eq!(
        state.acquired_assertions,
        [
            (
                SYSTEM_IDLE_ASSERTION_TYPE.to_string(),
                ASSERTION_NAME.to_string()
            ),
            (
                DISPLAY_IDLE_ASSERTION_TYPE.to_string(),
                ASSERTION_NAME.to_string()
            )
        ]
    );
    assert_eq!(state.released_ids, [PowerAssertionId(10)]);
}

#[test]
fn releases_system_idle_assertion_when_dropped() {
    // Given
    let api = FakePowerAssertions::new();

    // When
    {
        let mut keep_awake = KeepAwake::new(api.clone());
        keep_awake.start(false, true).unwrap();
    }

    // Then
    let state = api.state.borrow();
    assert_eq!(state.released_ids, [PowerAssertionId(10)]);
}

#[test]
fn propagates_acquire_error() {
    // Given
    let api = FakePowerAssertions::new();
    api.state.borrow_mut().acquire_result = Err(PowerAssertionError::new(
        PowerAssertionOperation::Acquire,
        -1,
    ));
    let mut keep_awake = KeepAwake::new(api.clone());

    // When
    let result = keep_awake.start(false, true);

    // Then
    assert_eq!(
        result,
        Err(PowerAssertionError::new(
            PowerAssertionOperation::Acquire,
            -1
        ))
    );
    assert!(api.state.borrow().released_ids.is_empty());
}
