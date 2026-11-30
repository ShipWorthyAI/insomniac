use crate::blink::{self, Point, Rect};
use insomniac_core::blink::Offset;
use insomniac_core::engine::{EngineConfig, cycle_gates_allow};
use insomniac_core::schedule::ScheduleConfig;
use rand::SeedableRng;
use rand::rngs::StdRng;

use super::IntegrationMouse;

#[test]
fn contract_once_mode_bypasses_idle_and_schedule_gates() {
    use chrono::Timelike;
    use insomniac_core::schedule::{TimeOfDay, now_local};

    let now = now_local();
    let outside_start = TimeOfDay {
        hour: ((now.hour() + 2) % 24) as u8,
        minute: 0,
    };
    let outside_end = TimeOfDay {
        hour: ((now.hour() + 3) % 24) as u8,
        minute: 0,
    };

    let idle_blocked = EngineConfig {
        dry_run: true,
        interval_ns: 60_000_000_000,
        idle_threshold_seconds: 60,
        schedule: ScheduleConfig::default(),
    };
    assert!(
        !cycle_gates_allow(idle_blocked, 5.0),
        "main loop would skip blink while user is active"
    );

    let schedule_blocked = EngineConfig {
        dry_run: true,
        interval_ns: 60_000_000_000,
        idle_threshold_seconds: 0,
        schedule: ScheduleConfig {
            start: Some(outside_start),
            end: Some(outside_end),
            weekdays: 0,
        },
    };
    assert!(
        !cycle_gates_allow(schedule_blocked, 120.0),
        "main loop would skip blink outside schedule window"
    );

    let mut mouse = IntegrationMouse {
        position: Point { x: 5.0, y: 5.0 },
        move_calls: 0,
        bounds: Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        },
    };
    let mut rng = StdRng::seed_from_u64(12345);
    let result = blink::perform(&mut mouse, &mut rng, true).unwrap();
    assert_eq!(mouse.move_calls, 0);
    assert!(!result.did_move);
    assert_ne!(result.offset, Offset { dx: 0, dy: 0 });
}

#[test]
fn contract_once_mode_performs_single_blink_without_moving_in_dry_run() {
    let mut mouse = IntegrationMouse {
        position: Point { x: 5.0, y: 5.0 },
        move_calls: 0,
        bounds: Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        },
    };
    let mut rng = StdRng::seed_from_u64(12345);

    let result = blink::perform(&mut mouse, &mut rng, true).unwrap();
    assert_eq!(mouse.move_calls, 0);
    assert!(!result.did_move);
    assert_ne!(result.offset, Offset { dx: 0, dy: 0 });
}

#[test]
fn contract_once_mode_performs_single_live_blink_with_two_moves() {
    let mut mouse = IntegrationMouse {
        position: Point { x: 5.0, y: 5.0 },
        move_calls: 0,
        bounds: Rect {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        },
    };
    let mut rng = StdRng::seed_from_u64(12345);

    let result = blink::perform(&mut mouse, &mut rng, false).unwrap();
    assert_eq!(mouse.move_calls, 2);
    assert!(result.did_move);
    assert_ne!(result.offset, Offset { dx: 0, dy: 0 });
}
