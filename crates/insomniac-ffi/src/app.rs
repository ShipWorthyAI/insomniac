//! The state behind the C ABI: the shared config and at most one engine.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use insomniac_core::blink::MouseApi;
use insomniac_core::config::{self, Config, ConfigError};
use insomniac_core::engine::{Engine, EngineConfig, EngineHandle};
use insomniac_core::idle::IdleApi;
use insomniac_core::runtime_status;

use crate::events::{EventQueue, QueueSink};

fn config_file_path_from_home(home: Option<OsString>) -> Result<PathBuf, ConfigError> {
    let home = home.ok_or(ConfigError::Io)?;
    Ok(PathBuf::from(home).join("Library/Application Support/insomniac/config.json"))
}

fn config_file_path() -> Result<PathBuf, ConfigError> {
    config_file_path_from_home(std::env::var_os("HOME"))
}

/// The settings the menu can change. The rest of the config (idle threshold, schedule) stays in
/// [`App::config`], so saving from the menu writes it back unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSettings {
    pub interval_minutes: u32,
    pub dry_run: bool,
    pub verbose: bool,
    pub allow_display_sleep: bool,
}

struct RunningEngine {
    handle: EngineHandle,
    config: Config,
    interval: Duration,
}

pub struct App {
    config: Config,
    engine: Option<RunningEngine>,
    events: Arc<EventQueue>,
}

impl App {
    pub fn new(events: Arc<EventQueue>) -> Self {
        Self {
            config: config::defaults(),
            engine: None,
            events,
        }
    }

    pub fn settings(&self) -> MenuSettings {
        MenuSettings {
            interval_minutes: self.config.interval_minutes,
            dry_run: self.config.dry_run,
            verbose: self.config.verbose,
            allow_display_sleep: self.config.allow_display_sleep,
        }
    }

    /// Reads the config file the CLI also reads. On failure the defaults are in effect.
    pub fn load_config(&mut self) -> Result<(), String> {
        self.config = config::defaults();
        let path = config_file_path()
            .map_err(|err| format!("Failed to resolve config path: {}", err.name()))?;
        self.config = config::load_config_from_path(&path).map_err(|err| {
            format!(
                "Failed to load config from {}: {}",
                path.display(),
                err.name()
            )
        })?;
        Ok(())
    }

    /// Puts `settings` into effect, then validates and saves the whole config.
    pub fn save_config(&mut self, settings: MenuSettings) -> Result<(), String> {
        self.config.interval_minutes = settings.interval_minutes;
        self.config.dry_run = settings.dry_run;
        self.config.verbose = settings.verbose;
        self.config.allow_display_sleep = settings.allow_display_sleep;
        config::validate(&self.config).map_err(|err| err.name())?;
        let path = config_file_path().map_err(|err| err.name())?;
        config::save_config_to_path(&path, self.config.clone()).map_err(|err| err.name())
    }

    /// The blink interval an engine started now would use, or why none can start.
    pub fn engine_interval(&self) -> Result<Duration, String> {
        let engine_config = EngineConfig::from_config(&self.config).map_err(|err| err.name())?;
        Ok(Duration::from_nanos(engine_config.interval_ns))
    }

    pub fn engine_is_running(&self) -> bool {
        self.engine
            .as_ref()
            .is_some_and(|engine| engine.handle.is_running())
    }

    pub fn start_engine<M, I>(&mut self, generation: u64, mouse: M, idle: I) -> Result<(), String>
    where
        M: MouseApi + Send + 'static,
        I: IdleApi + 'static,
    {
        if self.engine_is_running() {
            return Err("engine is already running".to_string());
        }
        let engine_config = EngineConfig::from_config(&self.config).map_err(|err| err.name())?;
        self.stop_engine();
        let sink = QueueSink {
            generation,
            events: Arc::clone(&self.events),
        };
        self.engine = Some(RunningEngine {
            handle: Engine::spawn(engine_config, mouse, idle, seed_from_time(), sink),
            config: self.config.clone(),
            interval: Duration::from_nanos(engine_config.interval_ns),
        });
        Ok(())
    }

    /// Stops the engine and waits for its thread. Everything it reported is queued on return.
    pub fn stop_engine(&mut self) {
        if let Some(engine) = self.engine.take() {
            engine.handle.stop();
            engine.handle.join();
        }
    }

    /// Writes the status file `insomniac status` reads, with the next blink one interval away.
    pub fn write_status(&self) -> Result<(), String> {
        let engine = self.engine.as_ref().ok_or("no engine was started")?;
        let next_blink_at_ms =
            runtime_status::now_ms().saturating_add(engine.interval.as_millis() as u64);
        runtime_status::write_status(&runtime_status::status_from_config(
            &engine.config,
            next_blink_at_ms,
        ))
        .map_err(|err| err.to_string())
    }
}

fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::time::Instant;

    use insomniac_core::blink::{Point, Rect};

    use super::*;
    use crate::events::{Event, EventKind};

    struct TestMouse {
        fails: bool,
    }

    impl MouseApi for TestMouse {
        fn get_position(&mut self) -> Result<Point, Box<dyn Error>> {
            if self.fails {
                return Err("simulated mouse error".into());
            }
            Ok(Point { x: 50.0, y: 50.0 })
        }

        fn move_to(&mut self, _point: Point) -> Result<(), Box<dyn Error>> {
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

    struct TestIdle;

    impl IdleApi for TestIdle {
        fn seconds_since_last_input(&self) -> f64 {
            f64::INFINITY
        }
    }

    fn wait_for_event(events: &EventQueue) -> Event {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(event) = events.pop() {
                return event;
            }
            assert!(Instant::now() < deadline, "the engine reported nothing");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn config_file_path_errors_when_home_is_missing() {
        assert_eq!(config_file_path_from_home(None), Err(ConfigError::Io));
    }

    #[test]
    fn events_carry_the_generation_of_the_engine_that_sent_them() {
        let events = Arc::new(EventQueue::default());
        let mut app = App::new(Arc::clone(&events));

        app.start_engine(7, TestMouse { fails: false }, TestIdle)
            .expect("the default config should start an engine");
        assert!(app.engine_is_running());
        let first = wait_for_event(&events);
        app.stop_engine();

        assert_eq!(first.generation, 7);
        assert_eq!(first.kind, EventKind::Blinked);
        assert!(!app.engine_is_running());
        // `stop_engine` joins the worker, so its last event is already queued.
        assert_eq!(
            events.pop(),
            Some(Event {
                generation: 7,
                kind: EventKind::Stopped
            })
        );
    }

    #[test]
    fn a_mouse_failure_is_reported_before_the_engine_stops() {
        let events = Arc::new(EventQueue::default());
        let mut app = App::new(Arc::clone(&events));

        app.start_engine(1, TestMouse { fails: true }, TestIdle)
            .expect("the default config should start an engine");

        assert_eq!(
            wait_for_event(&events).kind,
            EventKind::Error("simulated mouse error".to_string())
        );
        assert_eq!(wait_for_event(&events).kind, EventKind::Stopped);
        app.stop_engine();
    }

    #[test]
    fn a_second_engine_is_refused_while_one_is_running() {
        let mut app = App::new(Arc::new(EventQueue::default()));
        app.start_engine(1, TestMouse { fails: false }, TestIdle)
            .expect("the default config should start an engine");

        assert!(
            app.start_engine(2, TestMouse { fails: false }, TestIdle)
                .is_err()
        );
        app.stop_engine();
    }
}
