use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::blink::{self, BlinkResult, MouseApi};
use crate::config::{self, Config, ConfigError};
use crate::idle::{self, IdleApi};
use crate::schedule::{self, ScheduleConfig};

const SLEEP_SLICE_NS: u64 = 1_000_000_000;

/// Configuration for a running engine instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineConfig {
    pub dry_run: bool,
    pub interval_ns: u64,
    pub idle_threshold_seconds: u32,
    pub schedule: ScheduleConfig,
}

impl EngineConfig {
    pub fn from_config(cfg: &Config) -> Result<Self, ConfigError> {
        config::validate(cfg)?;
        let interval_ns = config::interval_to_nanos(cfg.interval_minutes)?;
        Ok(Self {
            dry_run: cfg.dry_run,
            interval_ns,
            idle_threshold_seconds: cfg.idle_threshold_seconds,
            schedule: schedule::schedule_from_config(cfg)?,
        })
    }
}

/// Events emitted by the engine loop for consumers (CLI, menubar app, tests).
#[derive(Debug, Clone, PartialEq)]
pub enum EngineEvent {
    Blinked(BlinkResult),
    DryRun(BlinkResult),
    Error(String),
    Stopped,
}

/// Receives engine events on the worker thread.
pub trait EventSink: Send {
    fn on_event(&mut self, event: EngineEvent);
}

/// Handle to a background engine thread.
pub struct EngineHandle {
    stop: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl EngineHandle {
    /// Signals the engine loop to stop. Safe to call from any thread.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Returns whether the engine worker thread is still running.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Waits for the engine thread to finish.
    pub fn join(mut self) {
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

/// Returns whether the main loop may perform a blink cycle at the current moment.
///
/// [`Engine::spawn`] uses this before each cycle. `--once` (CLI §13) intentionally
/// bypasses these gates and always performs its single cycle after validation.
pub fn cycle_gates_allow(config: EngineConfig, idle_seconds: f64) -> bool {
    !idle::should_pause_for_activity(idle_seconds, config.idle_threshold_seconds)
        && (!config.schedule.is_enabled()
            || schedule::is_within_window(config.schedule, schedule::now_local()))
}

/// Sleep duration while main-loop gates block the next blink cycle.
///
/// Idle gating polls every second; schedule-outside-window polling uses one minute.
pub fn gate_sleep_ns(config: EngineConfig, idle_seconds: f64) -> u64 {
    if idle::should_pause_for_activity(idle_seconds, config.idle_threshold_seconds) {
        SLEEP_SLICE_NS
    } else {
        60 * SLEEP_SLICE_NS
    }
}

pub struct Engine;

impl Engine {
    /// Spawns the blink loop on a background thread.
    ///
    /// The per-engine `stop` flag is exposed through [`EngineHandle::stop`]. External
    /// signal handlers (e.g. SIGINT in the CLI crate) should call that method to
    /// request a clean shutdown.
    pub fn spawn<M, I, S>(
        config: EngineConfig,
        mouse: M,
        idle: I,
        rng_seed: u64,
        sink: S,
    ) -> EngineHandle
    where
        M: MouseApi + Send + 'static,
        I: IdleApi + Send + 'static,
        S: EventSink + Send + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let running = Arc::new(AtomicBool::new(true));
        let worker_stop = Arc::clone(&stop);
        let worker_running = Arc::clone(&running);

        let thread = thread::spawn(move || {
            run_loop(config, mouse, idle, rng_seed, worker_stop, sink);
            worker_running.store(false, Ordering::SeqCst);
        });

        EngineHandle {
            stop,
            running,
            thread: Some(thread),
        }
    }
}

fn run_loop<M, I, S>(
    config: EngineConfig,
    mut mouse: M,
    idle: I,
    rng_seed: u64,
    stop: Arc<AtomicBool>,
    mut sink: S,
) where
    M: MouseApi,
    I: IdleApi,
    S: EventSink,
{
    let mut rng = StdRng::seed_from_u64(rng_seed);

    while !stop.load(Ordering::SeqCst) {
        let idle_seconds = idle.seconds_since_last_input();
        if !cycle_gates_allow(config, idle_seconds) {
            sleep_interruptible(gate_sleep_ns(config, idle_seconds), &stop);
            continue;
        }

        match blink::perform(&mut mouse, &mut rng, config.dry_run) {
            Ok(result) => {
                if result.did_move {
                    sink.on_event(EngineEvent::Blinked(result));
                } else {
                    sink.on_event(EngineEvent::DryRun(result));
                }
            }
            Err(err) => {
                sink.on_event(EngineEvent::Error(err.to_string()));
                break;
            }
        }

        sleep_interruptible(config.interval_ns, &stop);
    }

    sink.on_event(EngineEvent::Stopped);
}

fn sleep_interruptible(total_ns: u64, stop: &AtomicBool) {
    let mut remaining = total_ns;
    while remaining > 0 && !stop.load(Ordering::SeqCst) {
        let chunk = remaining.min(SLEEP_SLICE_NS);
        thread::sleep(Duration::from_nanos(chunk));
        remaining -= chunk;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blink::{Offset, Point, Rect};
    use crate::idle::MockIdle;
    use chrono::Timelike;
    use std::sync::Mutex;
    use std::time::Instant;

    struct RecordingSink {
        events: Arc<Mutex<Vec<EngineEvent>>>,
    }

    impl RecordingSink {
        fn new() -> Self {
            Self {
                events: Arc::new(Mutex::new(Vec::new())),
            }
        }
    }

    impl EventSink for RecordingSink {
        fn on_event(&mut self, event: EngineEvent) {
            self.events.lock().unwrap().push(event);
        }
    }

    struct TestMouse {
        position: Point,
        move_calls: usize,
        fail_on_perform: bool,
    }

    impl MouseApi for TestMouse {
        fn get_position(&mut self) -> Result<Point, Box<dyn std::error::Error>> {
            if self.fail_on_perform {
                Err("simulated mouse error".into())
            } else {
                Ok(self.position)
            }
        }

        fn move_to(&mut self, point: Point) -> Result<(), Box<dyn std::error::Error>> {
            self.move_calls += 1;
            self.position = point;
            Ok(())
        }

        fn get_bounds(&self, _point: Point) -> Rect {
            Rect {
                min_x: 0.0,
                min_y: 0.0,
                max_x: 100.0,
                max_y: 100.0,
            }
        }
    }

    fn short_config(dry_run: bool) -> EngineConfig {
        EngineConfig {
            dry_run,
            interval_ns: 50_000_000,
            idle_threshold_seconds: 0,
            schedule: ScheduleConfig::default(),
        }
    }

    #[test]
    fn gate_sleep_ns_prefers_idle_polling_when_both_gates_block() {
        use crate::schedule::TimeOfDay;

        let now = schedule::now_local();
        let outside_start = TimeOfDay {
            hour: ((now.hour() + 2) % 24) as u8,
            minute: 0,
        };
        let outside_end = TimeOfDay {
            hour: ((now.hour() + 3) % 24) as u8,
            minute: 0,
        };
        let config = EngineConfig {
            dry_run: true,
            interval_ns: 1,
            idle_threshold_seconds: 60,
            schedule: ScheduleConfig {
                start: Some(outside_start),
                end: Some(outside_end),
                weekdays: 0,
            },
        };
        assert!(!cycle_gates_allow(config, 5.0));
        assert_eq!(gate_sleep_ns(config, 5.0), SLEEP_SLICE_NS);
        assert_eq!(gate_sleep_ns(config, 120.0), 60 * SLEEP_SLICE_NS);
    }

    #[test]
    fn cycle_gates_allow_respects_idle_and_schedule() {
        use crate::schedule::TimeOfDay;

        let base = EngineConfig {
            dry_run: true,
            interval_ns: 1,
            idle_threshold_seconds: 60,
            schedule: ScheduleConfig::default(),
        };
        assert!(!cycle_gates_allow(base, 5.0));
        assert!(cycle_gates_allow(base, 120.0));

        let now = schedule::now_local();
        let outside_start = TimeOfDay {
            hour: ((now.hour() + 2) % 24) as u8,
            minute: 0,
        };
        let outside_end = TimeOfDay {
            hour: ((now.hour() + 3) % 24) as u8,
            minute: 0,
        };
        let scheduled = EngineConfig {
            idle_threshold_seconds: 0,
            schedule: ScheduleConfig {
                start: Some(outside_start),
                end: Some(outside_end),
                weekdays: 0,
            },
            ..base
        };
        assert!(!cycle_gates_allow(scheduled, 120.0));
    }

    #[test]
    fn engine_config_from_config_applies_interval_and_dry_run() {
        let mut cfg = config::defaults();
        cfg.interval_minutes = 5;
        cfg.dry_run = true;

        let engine_cfg = EngineConfig::from_config(&cfg).unwrap();
        assert!(engine_cfg.dry_run);
        assert_eq!(
            engine_cfg.interval_ns,
            config::interval_to_nanos(5).unwrap()
        );
    }

    #[test]
    fn engine_runs_blink_loop_on_background_thread() {
        let sink = RecordingSink::new();
        let events = Arc::clone(&sink.events);
        let mouse = TestMouse {
            position: Point { x: 10.0, y: 20.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let handle = Engine::spawn(
            short_config(false),
            mouse,
            MockIdle { seconds: 120.0 },
            12345,
            sink,
        );
        assert!(handle.is_running());

        thread::sleep(Duration::from_millis(20));
        handle.stop();
        handle.join();

        let collected = events.lock().unwrap();
        assert!(
            collected
                .iter()
                .any(|event| matches!(event, EngineEvent::Blinked(_))),
            "expected at least one Blinked event, got {collected:?}"
        );
        assert!(
            collected
                .iter()
                .any(|event| matches!(event, EngineEvent::Stopped)),
            "expected Stopped event, got {collected:?}"
        );
    }

    #[test]
    fn engine_handle_stop_and_join_cleanly() {
        let sink = RecordingSink::new();
        let mouse = TestMouse {
            position: Point { x: 0.0, y: 0.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let handle = Engine::spawn(
            EngineConfig {
                dry_run: true,
                interval_ns: 500_000_000,
                idle_threshold_seconds: 0,
                schedule: ScheduleConfig::default(),
            },
            mouse,
            MockIdle { seconds: 120.0 },
            99,
            sink,
        );

        thread::sleep(Duration::from_millis(10));
        assert!(handle.is_running());
        handle.stop();
        handle.join();
    }

    #[test]
    fn engine_emits_dry_run_events_without_moving_cursor() {
        let sink = RecordingSink::new();
        let events = Arc::clone(&sink.events);
        let mouse = TestMouse {
            position: Point { x: 5.0, y: 5.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let handle = Engine::spawn(
            short_config(true),
            mouse,
            MockIdle { seconds: 120.0 },
            12345,
            sink,
        );
        thread::sleep(Duration::from_millis(20));
        handle.stop();
        handle.join();

        let collected = events.lock().unwrap();
        let dry_run = collected
            .iter()
            .find_map(|event| match event {
                EngineEvent::DryRun(result) => Some(result),
                _ => None,
            })
            .expect("expected DryRun event");

        assert!(!dry_run.did_move);
        assert_eq!(dry_run.original, Point { x: 5.0, y: 5.0 });
        assert_ne!(dry_run.offset, Offset { dx: 0, dy: 0 });
    }

    #[test]
    fn engine_emits_error_and_stops_on_mouse_failure() {
        let sink = RecordingSink::new();
        let events = Arc::clone(&sink.events);
        let mouse = TestMouse {
            position: Point { x: 0.0, y: 0.0 },
            move_calls: 0,
            fail_on_perform: true,
        };

        let handle = Engine::spawn(
            short_config(false),
            mouse,
            MockIdle { seconds: 120.0 },
            1,
            sink,
        );
        thread::sleep(Duration::from_millis(50));
        handle.join();

        let collected = events.lock().unwrap();
        assert_eq!(collected.len(), 2);
        assert!(matches!(collected[0], EngineEvent::Error(_)));
        assert!(matches!(collected[1], EngineEvent::Stopped));
    }

    #[test]
    fn engine_sleep_is_interruptible_by_stop_flag() {
        let sink = RecordingSink::new();
        let mouse = TestMouse {
            position: Point { x: 0.0, y: 0.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let handle = Engine::spawn(
            EngineConfig {
                dry_run: true,
                interval_ns: 2_000_000_000,
                idle_threshold_seconds: 0,
                schedule: ScheduleConfig::default(),
            },
            mouse,
            MockIdle { seconds: 120.0 },
            7,
            sink,
        );

        thread::sleep(Duration::from_millis(30));
        let started = Instant::now();
        handle.stop();
        handle.join();
        let elapsed = started.elapsed();

        // Stop is checked between 1s sleep slices, so shutdown may take up to one slice.
        assert!(
            elapsed < Duration::from_millis(1500),
            "join should not wait for the full interval: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(2),
            "join waited for the full configured interval: {elapsed:?}"
        );
    }

    #[test]
    fn engine_skips_blink_outside_schedule_window() {
        use crate::schedule::TimeOfDay;

        let sink = RecordingSink::new();
        let events = Arc::clone(&sink.events);
        let mouse = TestMouse {
            position: Point { x: 0.0, y: 0.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let now = schedule::now_local();
        let outside_start = TimeOfDay {
            hour: ((now.hour() + 2) % 24) as u8,
            minute: 0,
        };
        let outside_end = TimeOfDay {
            hour: ((now.hour() + 3) % 24) as u8,
            minute: 0,
        };

        let handle = Engine::spawn(
            EngineConfig {
                dry_run: true,
                interval_ns: 50_000_000,
                idle_threshold_seconds: 0,
                schedule: ScheduleConfig {
                    start: Some(outside_start),
                    end: Some(outside_end),
                    weekdays: 0,
                },
            },
            mouse,
            MockIdle { seconds: 120.0 },
            42,
            sink,
        );

        thread::sleep(Duration::from_millis(80));
        handle.stop();
        handle.join();

        let collected = events.lock().unwrap();
        assert!(
            !collected
                .iter()
                .any(|event| matches!(event, EngineEvent::Blinked(_) | EngineEvent::DryRun(_))),
            "expected no blink outside schedule, got {collected:?}"
        );
    }

    #[test]
    fn engine_skips_blink_while_user_is_active() {
        let sink = RecordingSink::new();
        let events = Arc::clone(&sink.events);
        let mouse = TestMouse {
            position: Point { x: 0.0, y: 0.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let handle = Engine::spawn(
            EngineConfig {
                dry_run: true,
                interval_ns: 50_000_000,
                idle_threshold_seconds: 60,
                schedule: ScheduleConfig::default(),
            },
            mouse,
            MockIdle { seconds: 5.0 },
            42,
            sink,
        );

        thread::sleep(Duration::from_millis(80));
        handle.stop();
        handle.join();

        let collected = events.lock().unwrap();
        assert!(
            !collected
                .iter()
                .any(|event| matches!(event, EngineEvent::Blinked(_) | EngineEvent::DryRun(_))),
            "expected no blink while user active, got {collected:?}"
        );
    }

    #[test]
    fn engine_blinks_when_user_is_idle_long_enough() {
        let sink = RecordingSink::new();
        let events = Arc::clone(&sink.events);
        let mouse = TestMouse {
            position: Point { x: 0.0, y: 0.0 },
            move_calls: 0,
            fail_on_perform: false,
        };

        let handle = Engine::spawn(
            EngineConfig {
                dry_run: true,
                interval_ns: 50_000_000,
                idle_threshold_seconds: 60,
                schedule: ScheduleConfig::default(),
            },
            mouse,
            MockIdle { seconds: 120.0 },
            42,
            sink,
        );

        thread::sleep(Duration::from_millis(20));
        handle.stop();
        handle.join();

        let collected = events.lock().unwrap();
        assert!(
            collected
                .iter()
                .any(|event| matches!(event, EngineEvent::DryRun(_))),
            "expected blink when user idle, got {collected:?}"
        );
    }
}
