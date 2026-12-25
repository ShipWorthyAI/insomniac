//! C ABI over `insomniac-core` for the Blood menubar app (`apps/menubar`).
//!
//! The app links this crate as a static archive so that it and the CLI share one config, engine,
//! metrics and status-file implementation. Only what the app calls is exposed.
//!
//! # Contract
//!
//! - **State.** There is one app per process, so the library keeps its own state and hands out no
//!   handles. Nothing it returns has to be freed.
//! - **Buffers.** Every pointer belongs to the caller and is used only until the call returns.
//!   Text is UTF-8 with an explicit length and no terminator, cut at a character boundary if the
//!   buffer is too small.
//! - **Threads.** Call everything from the app's main thread. The one callback, `wake`, runs on
//!   the engine's thread: it must be safe there, must not block and must not call back in.
//! - **Failures.** A function that can fail returns [`OK`] or [`FAILED`]; read the reason with
//!   [`insomniac_ffi_last_error`] on the same thread before the next call.
//! - **Panics.** None crosses the boundary. A panic in a call becomes [`FAILED`] (or the
//!   function's documented idle value). A panic on any Rust thread is also queued as
//!   [`EVENT_PANICKED`] so the app can log it.

use std::any::Any;
use std::cell::RefCell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use insomniac_core::metrics::{self, Metrics};
use insomniac_core::runtime_status;

mod app;
mod events;
mod host;

use app::{App, MenuSettings};
pub use events::WakeFn;
use events::{Event, EventKind, EventQueue};

pub const OK: i32 = 0;
pub const FAILED: i32 = -1;

pub const EVENT_BLINKED: u32 = 1;
pub const EVENT_DRY_RUN: u32 = 2;
pub const EVENT_ERROR: u32 = 3;
pub const EVENT_STOPPED: u32 = 4;
pub const EVENT_PANICKED: u32 = 5;

/// The settings the menu shows and changes. Flags are 0 or 1.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InsomniacSettings {
    pub interval_minutes: u32,
    pub dry_run: u32,
    pub verbose: u32,
    pub allow_display_sleep: u32,
}

impl From<MenuSettings> for InsomniacSettings {
    fn from(settings: MenuSettings) -> Self {
        Self {
            interval_minutes: settings.interval_minutes,
            dry_run: settings.dry_run.into(),
            verbose: settings.verbose.into(),
            allow_display_sleep: settings.allow_display_sleep.into(),
        }
    }
}

impl From<InsomniacSettings> for MenuSettings {
    fn from(settings: InsomniacSettings) -> Self {
        Self {
            interval_minutes: settings.interval_minutes,
            dry_run: settings.dry_run != 0,
            verbose: settings.verbose != 0,
            allow_display_sleep: settings.allow_display_sleep != 0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InsomniacMetrics {
    pub total_blinks: u64,
    pub session_count: u64,
    pub average_blinks_per_session: f64,
}

impl From<Metrics> for InsomniacMetrics {
    fn from(metrics: Metrics) -> Self {
        Self {
            total_blinks: metrics.total_blinks,
            session_count: metrics.session_count,
            average_blinks_per_session: metrics.average_blinks_per_session(),
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InsomniacEvent {
    /// What the app passed to [`insomniac_ffi_engine_start`], or 0 for [`EVENT_PANICKED`].
    pub generation: u64,
    /// One of the `EVENT_*` constants.
    pub kind: u32,
    /// Bytes of text written for [`EVENT_ERROR`] and [`EVENT_PANICKED`], otherwise 0.
    pub message_len: u32,
}

static EVENTS: LazyLock<Arc<EventQueue>> = LazyLock::new(Arc::default);
static APP: LazyLock<Mutex<App>> = LazyLock::new(|| Mutex::new(App::new(Arc::clone(&EVENTS))));

thread_local! {
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

fn app() -> MutexGuard<'static, App> {
    APP.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `body` with panics caught, recording why it failed for [`insomniac_ffi_last_error`].
fn guard<T>(on_failure: T, body: impl FnOnce() -> Result<T, String>) -> T {
    let result = panic::catch_unwind(AssertUnwindSafe(body))
        .unwrap_or_else(|payload| Err(format!("panicked: {}", panic_message(&*payload))));
    let (value, error) = match result {
        Ok(value) => (value, String::new()),
        Err(error) => (on_failure, error),
    };
    LAST_ERROR.with_borrow_mut(|last| *last = error);
    value
}

fn panic_message(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&'static str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("non-string panic payload")
}

/// Copies as much of `text` as fits and returns the bytes written.
///
/// # Safety
///
/// `buffer` is null or valid for writing `capacity` bytes.
unsafe fn write_text(text: &str, buffer: *mut u8, capacity: usize) -> usize {
    if buffer.is_null() {
        return 0;
    }
    let len = text.floor_char_boundary(capacity);
    // SAFETY: `len <= capacity`, and `buffer` is the caller's own memory, so it can't overlap.
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buffer, len) };
    len
}

/// # Safety
///
/// `out` is null or valid for writing a `T`.
unsafe fn write_out<T>(out: *mut T, value: T) -> Result<(), String> {
    if out.is_null() {
        return Err("output pointer is null".to_string());
    }
    // SAFETY: not null, and valid for writing by this function's contract.
    unsafe { out.write(value) };
    Ok(())
}

/// Sets the function that announces queued events and starts queueing panics. Call it first.
#[unsafe(no_mangle)]
pub extern "C" fn insomniac_ffi_init(wake: Option<WakeFn>) {
    guard((), || {
        EVENTS.set_wake(wake);
        static HOOK: std::sync::Once = std::sync::Once::new();
        HOOK.call_once(|| {
            let default_hook = panic::take_hook();
            panic::set_hook(Box::new(move |info| {
                let location = info
                    .location()
                    .map_or_else(|| "unknown location".to_string(), ToString::to_string);
                let payload = panic_message(info.payload());
                EVENTS.push(Event {
                    generation: 0,
                    kind: EventKind::Panicked(format!("panic at {location}: {payload}")),
                });
                default_hook(info);
            }));
        });
        Ok(())
    });
}

/// Loads the shared config file and writes the settings now in effect to `out`.
///
/// On [`FAILED`] those are the defaults.
///
/// # Safety
///
/// `out` is null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_config_load(out: *mut InsomniacSettings) -> i32 {
    guard(FAILED, || {
        let mut app = app();
        let loaded = app.load_config();
        // SAFETY: forwarded from this function's contract.
        unsafe { write_out(out, app.settings().into()) }?;
        loaded.map(|()| OK)
    })
}

/// Puts `settings` into effect and saves the config, keeping every setting the menu doesn't have.
///
/// If saving fails, `settings` stay in effect for this process.
///
/// # Safety
///
/// `settings` is null or points to an initialized value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_config_save(settings: *const InsomniacSettings) -> i32 {
    guard(FAILED, || {
        // SAFETY: forwarded from this function's contract.
        let settings = unsafe { settings.as_ref() }.ok_or("settings pointer is null")?;
        app().save_config((*settings).into()).map(|()| OK)
    })
}

/// Writes the interval an engine started now would use. Fails if the config can't run.
///
/// # Safety
///
/// `out` is null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_engine_interval_ns(out: *mut u64) -> i32 {
    guard(FAILED, || {
        let interval = app().engine_interval()?;
        // SAFETY: forwarded from this function's contract.
        unsafe { write_out(out, interval.as_nanos() as u64) }?;
        Ok(OK)
    })
}

/// Starts the engine on its own thread. Its events carry `generation`. Fails if one is running.
#[unsafe(no_mangle)]
pub extern "C" fn insomniac_ffi_engine_start(generation: u64) -> i32 {
    guard(FAILED, || {
        app()
            .start_engine(
                generation,
                host::SystemMouse::new(),
                host::SystemIdle::new(),
            )
            .map(|()| OK)
    })
}

/// 1 while the engine's thread is running, otherwise 0.
#[unsafe(no_mangle)]
pub extern "C" fn insomniac_ffi_engine_is_running() -> i32 {
    guard(0, || Ok(app().engine_is_running().into()))
}

/// Stops the engine and waits for its thread, which checks for this at least once a second.
///
/// Every event it reported is queued by the time this returns. Does nothing without an engine.
#[unsafe(no_mangle)]
pub extern "C" fn insomniac_ffi_engine_stop() {
    guard((), || {
        app().stop_engine();
        Ok(())
    });
}

/// Takes the oldest queued event. Returns 1 if there was one, otherwise 0.
///
/// # Safety
///
/// `out` is null or valid for writing, and `message` is null or valid for writing `capacity`
/// bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_next_event(
    out: *mut InsomniacEvent,
    message: *mut u8,
    capacity: usize,
) -> i32 {
    guard(0, || {
        if out.is_null() {
            return Err("output pointer is null".to_string());
        }
        let Some(event) = EVENTS.pop() else {
            return Ok(0);
        };
        let (kind, text) = match &event.kind {
            EventKind::Blinked => (EVENT_BLINKED, ""),
            EventKind::DryRun => (EVENT_DRY_RUN, ""),
            EventKind::Error(text) => (EVENT_ERROR, text.as_str()),
            EventKind::Stopped => (EVENT_STOPPED, ""),
            EventKind::Panicked(text) => (EVENT_PANICKED, text.as_str()),
        };
        // `message_len` is a `u32`, so never write more than it can count.
        let capacity = capacity.min(u32::MAX as usize);
        // SAFETY: forwarded from this function's contract.
        unsafe {
            let message_len = write_text(text, message, capacity) as u32;
            write_out(
                out,
                InsomniacEvent {
                    generation: event.generation,
                    kind,
                    message_len,
                },
            )?;
        }
        Ok(1)
    })
}

/// Writes the status file `insomniac status` reads, for the engine that was started last.
#[unsafe(no_mangle)]
pub extern "C" fn insomniac_ffi_status_write() -> i32 {
    guard(FAILED, || app().write_status().map(|()| OK))
}

/// Removes the status file.
#[unsafe(no_mangle)]
pub extern "C" fn insomniac_ffi_status_clear() -> i32 {
    guard(FAILED, || {
        runtime_status::clear_status()
            .map(|()| OK)
            .map_err(|err| err.to_string())
    })
}

/// Reads the shared usage metrics. A missing or unreadable file reads as zeros.
///
/// # Safety
///
/// `out` is null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_metrics_load(out: *mut InsomniacMetrics) -> i32 {
    // SAFETY: forwarded from this function's contract.
    guard(FAILED, || unsafe {
        write_out(out, metrics::load().into()).map(|()| OK)
    })
}

/// Counts a session in the metrics file and writes the totals it now holds.
///
/// # Safety
///
/// `out` is null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_metrics_record_session(out: *mut InsomniacMetrics) -> i32 {
    // SAFETY: forwarded from this function's contract.
    guard(FAILED, || unsafe {
        let totals = metrics::record_session_start().map_err(|err| err.to_string())?;
        write_out(out, totals.into()).map(|()| OK)
    })
}

/// Counts a blink in the metrics file and writes the totals it now holds.
///
/// # Safety
///
/// `out` is null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_metrics_record_blink(out: *mut InsomniacMetrics) -> i32 {
    // SAFETY: forwarded from this function's contract.
    guard(FAILED, || unsafe {
        let totals = metrics::record_blink().map_err(|err| err.to_string())?;
        write_out(out, totals.into()).map(|()| OK)
    })
}

/// Copies why the previous call on this thread failed, and returns the bytes written.
///
/// Empty if it succeeded. Doesn't change the stored message.
///
/// # Safety
///
/// `buffer` is null or valid for writing `capacity` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insomniac_ffi_last_error(buffer: *mut u8, capacity: usize) -> usize {
    panic::catch_unwind(|| {
        // SAFETY: forwarded from this function's contract.
        LAST_ERROR.with_borrow(|last| unsafe { write_text(last, buffer, capacity) })
    })
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last_error() -> String {
        let mut buffer = [0; 256];
        // SAFETY: the buffer is writable for its whole length.
        let len = unsafe { insomniac_ffi_last_error(buffer.as_mut_ptr(), buffer.len()) };
        String::from_utf8(buffer[..len].to_vec()).expect("errors are UTF-8")
    }

    #[test]
    fn a_panic_becomes_a_failure_with_its_message() {
        let result = guard(FAILED, || -> Result<i32, String> { panic!("boom {}", 7) });

        assert_eq!(result, FAILED);
        assert_eq!(last_error(), "panicked: boom 7");
    }

    #[test]
    fn success_clears_the_previous_error() {
        guard(FAILED, || Err("first".to_string()));
        assert_eq!(last_error(), "first");

        guard(FAILED, || Ok(OK));

        assert_eq!(last_error(), "");
    }

    #[test]
    fn text_is_cut_at_a_character_boundary() {
        let mut buffer = [0; 4];

        // SAFETY: the buffer is writable for its whole length.
        let len = unsafe { write_text("abcé", buffer.as_mut_ptr(), buffer.len()) };

        assert_eq!(&buffer[..len], b"abc");
    }

    #[test]
    fn null_pointers_are_reported_instead_of_used() {
        // SAFETY: null is allowed by each function's contract.
        unsafe {
            assert_eq!(insomniac_ffi_config_save(std::ptr::null()), FAILED);
            assert_eq!(last_error(), "settings pointer is null");
            assert_eq!(
                insomniac_ffi_engine_interval_ns(std::ptr::null_mut()),
                FAILED
            );
            assert_eq!(last_error(), "output pointer is null");
            assert_eq!(
                insomniac_ffi_next_event(std::ptr::null_mut(), std::ptr::null_mut(), 0),
                0
            );
            assert_eq!(last_error(), "output pointer is null");
        }
    }

    #[test]
    fn metrics_include_the_average_the_cli_prints() {
        let metrics = Metrics {
            total_blinks: 9,
            session_count: 4,
            ..Metrics::default()
        };

        assert_eq!(
            InsomniacMetrics::from(metrics),
            InsomniacMetrics {
                total_blinks: 9,
                session_count: 4,
                average_blinks_per_session: 2.25,
            }
        );
    }
}
