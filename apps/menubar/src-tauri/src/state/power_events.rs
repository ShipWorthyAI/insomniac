//! System sleep/wake observation for menubar session lifecycle.
//!
//! Keep-awake assertions still prevent *automatic* idle system sleep while a
//! session is Active. This module reacts when the system is actually going to
//! sleep (including user-initiated Sleep) and when it has powered back on.

use std::ffi::c_void;
use std::ptr;

use core_foundation::base::TCFType;
use core_foundation::runloop::{CFRunLoop, CFRunLoopSource, kCFRunLoopCommonModes};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use super::AppState;

/// Pure session policy used by power-event handlers (testable without IOKit).
pub(crate) trait PowerSessionRuntime {
    fn stop_session(&self) -> Result<(), String>;
    fn start_at_login_enabled(&self) -> Result<bool, String>;
    fn start_session(&self) -> Result<(), String>;
}

pub(crate) fn handle_system_will_sleep(runtime: &impl PowerSessionRuntime) -> Result<(), String> {
    runtime.stop_session()
}

pub(crate) fn handle_system_did_wake(runtime: &impl PowerSessionRuntime) -> Result<(), String> {
    if runtime.start_at_login_enabled()? {
        runtime.start_session()
    } else {
        Ok(())
    }
}

struct TauriPowerSessionRuntime<'a> {
    app: &'a AppHandle,
    state: &'a AppState,
}

impl PowerSessionRuntime for TauriPowerSessionRuntime<'_> {
    fn stop_session(&self) -> Result<(), String> {
        self.state.set_active(self.app, false)
    }

    fn start_at_login_enabled(&self) -> Result<bool, String> {
        self.app
            .autolaunch()
            .is_enabled()
            .map_err(|e| e.to_string())
    }

    fn start_session(&self) -> Result<(), String> {
        self.state.set_active(self.app, true)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PowerSessionAction {
    Stop,
    MaybeStart,
}

fn dispatch_power_session_action(app: &AppHandle, action: PowerSessionAction) {
    let app_for_main = app.clone();
    if let Err(err) = app.run_on_main_thread(move || {
        let state = app_for_main.state::<AppState>();
        let runtime = TauriPowerSessionRuntime {
            app: &app_for_main,
            state: &state,
        };
        let result = match action {
            PowerSessionAction::Stop => handle_system_will_sleep(&runtime),
            PowerSessionAction::MaybeStart => handle_system_did_wake(&runtime),
        };
        if let Err(err) = result {
            log::error!("power session handler error: {err}");
        }
    }) {
        log::error!("failed to dispatch power session action on main thread: {err}");
    }
}

/// Holds IOKit system-power registration for the process lifetime.
///
/// Drop deregisters notifications and closes the root power domain connection.
pub(crate) struct SystemPowerObserver {
    root_port: iokit::IoConnect,
    notify_port: iokit::IoNotificationPortRef,
    notifier: iokit::IoObject,
    context: *mut PowerEventContext,
}

// SAFETY: The observer is only mutated during Drop. Callbacks only read the
// AppHandle from the context. IOKit handles are process-owned integers/pointers.
unsafe impl Send for SystemPowerObserver {}
// SAFETY: Same as Send — shared access is read-only until Drop.
unsafe impl Sync for SystemPowerObserver {}

struct PowerEventContext {
    app: AppHandle,
    root_port: iokit::IoConnect,
}

impl SystemPowerObserver {
    pub(crate) fn install(app: AppHandle) -> Result<Self, String> {
        let context = Box::new(PowerEventContext { app, root_port: 0 });
        let context_ptr = Box::into_raw(context);

        let mut notify_port: iokit::IoNotificationPortRef = ptr::null_mut();
        let mut notifier: iokit::IoObject = 0;

        // SAFETY: Category 8 - FFI boundary UB.
        // refcon points to a PowerEventContext leaked via Box::into_raw until Drop.
        // notify_port and notifier are valid out-pointers; the callback is a static
        // extern "C" function. On success IOKit owns the notification port until
        // IONotificationPortDestroy.
        let root_port = unsafe {
            iokit::IORegisterForSystemPower(
                context_ptr.cast::<c_void>(),
                &mut notify_port,
                Some(power_callback),
                &mut notifier,
            )
        };

        if root_port == 0 || notify_port.is_null() {
            // SAFETY: context was allocated with Box::into_raw above and registration failed.
            unsafe {
                drop(Box::from_raw(context_ptr));
            }
            return Err("IORegisterForSystemPower failed".to_string());
        }

        // SAFETY: context_ptr is the live allocation just registered with IOKit.
        unsafe {
            (*context_ptr).root_port = root_port;
        }

        // SAFETY: Category 8 - FFI boundary UB.
        // notify_port came from a successful IORegisterForSystemPower call.
        let source_ref = unsafe { iokit::IONotificationPortGetRunLoopSource(notify_port) };
        if source_ref.is_null() {
            // SAFETY: tear down partial registration; context still owned by us.
            unsafe {
                let mut notifier = notifier;
                iokit::IODeregisterForSystemPower(&mut notifier);
                iokit::IONotificationPortDestroy(notify_port);
                iokit::IOServiceClose(root_port);
                drop(Box::from_raw(context_ptr));
            }
            return Err("IONotificationPortGetRunLoopSource returned null".to_string());
        }

        // SAFETY: source_ref is a borrowed CFRunLoopSource owned by the notification
        // port (get rule). It remains valid until IONotificationPortDestroy.
        // Opaque *mut c_void is cast to the CFRunLoopSourceRef expected by CF.
        let source = unsafe { CFRunLoopSource::wrap_under_get_rule(source_ref.cast()) };
        // SAFETY: kCFRunLoopCommonModes is a process-lifetime CFString constant.
        unsafe {
            CFRunLoop::get_main().add_source(&source, kCFRunLoopCommonModes);
        }

        log::info!("Registered for system sleep/wake power notifications");

        Ok(Self {
            root_port,
            notify_port,
            notifier,
            context: context_ptr,
        })
    }
}

impl Drop for SystemPowerObserver {
    fn drop(&mut self) {
        // SAFETY: Category 8 - FFI boundary UB.
        // Handles came from a successful install and are released at most once here.
        unsafe {
            if self.notifier != 0 {
                iokit::IODeregisterForSystemPower(&mut self.notifier);
                self.notifier = 0;
            }
            if !self.notify_port.is_null() {
                iokit::IONotificationPortDestroy(self.notify_port);
                self.notify_port = ptr::null_mut();
            }
            if self.root_port != 0 {
                let _ = iokit::IOServiceClose(self.root_port);
                self.root_port = 0;
            }
            if !self.context.is_null() {
                drop(Box::from_raw(self.context));
                self.context = ptr::null_mut();
            }
        }
    }
}

// SAFETY: Category 8 - FFI boundary UB.
// IOKit invokes this callback with the refcon passed to IORegisterForSystemPower.
// messageArgument is only used as an opaque notification ID for IOAllowPowerChange
// on sleep-related messages, matching Apple's IOPMLib contract.
unsafe extern "C" fn power_callback(
    refcon: *mut c_void,
    _service: iokit::IoService,
    message_type: u32,
    message_argument: *mut c_void,
) {
    if refcon.is_null() {
        return;
    }

    // SAFETY: refcon is the PowerEventContext pointer installed by SystemPowerObserver::install
    // and remains valid until Drop.
    let context = unsafe { &*(refcon.cast::<PowerEventContext>()) };

    match message_type {
        iokit::K_IO_MESSAGE_CAN_SYSTEM_SLEEP => {
            // Idle sleep request. We hold keep-awake while Active, so this is rare
            // during a session. Allow without stopping — stop only on WillSleep so
            // a cancelled idle attempt (WillNotSleep) does not end the session.
            // SAFETY: root_port and message_argument follow IOPMLib's acknowledge contract.
            unsafe {
                let _ = iokit::IOAllowPowerChange(context.root_port, message_argument as isize);
            }
        }
        iokit::K_IO_MESSAGE_SYSTEM_WILL_SLEEP => {
            log::info!("System will sleep; stopping Insomniac session");
            dispatch_power_session_action(&context.app, PowerSessionAction::Stop);
            // Acknowledge immediately so manual sleep is not delayed by session teardown.
            // SAFETY: same IOPMLib acknowledge contract as CanSystemSleep.
            unsafe {
                let _ = iokit::IOAllowPowerChange(context.root_port, message_argument as isize);
            }
        }
        iokit::K_IO_MESSAGE_SYSTEM_HAS_POWERED_ON => {
            log::info!("System has powered on; evaluating Start at login auto-start");
            dispatch_power_session_action(&context.app, PowerSessionAction::MaybeStart);
        }
        _ => {}
    }
}

mod iokit {
    use std::ffi::c_void;

    pub(super) type IoConnect = u32;
    pub(super) type IoObject = u32;
    pub(super) type IoService = u32;
    pub(super) type IoReturn = i32;
    pub(super) type IoNotificationPortRef = *mut c_void;
    pub(super) type CfRunLoopSourceRef = *mut c_void;

    /// `iokit_common_msg(0x270)` — idle sleep permission request.
    pub(super) const K_IO_MESSAGE_CAN_SYSTEM_SLEEP: u32 = 0xE000_0270;
    /// `iokit_common_msg(0x280)` — sleep is beginning (must acknowledge).
    pub(super) const K_IO_MESSAGE_SYSTEM_WILL_SLEEP: u32 = 0xE000_0280;
    /// `iokit_common_msg(0x300)` — system and devices have woken.
    pub(super) const K_IO_MESSAGE_SYSTEM_HAS_POWERED_ON: u32 = 0xE000_0300;

    pub(super) type IoServiceInterestCallback = Option<
        unsafe extern "C" fn(
            refcon: *mut c_void,
            service: IoService,
            message_type: u32,
            message_argument: *mut c_void,
        ),
    >;

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        pub(super) fn IORegisterForSystemPower(
            refcon: *mut c_void,
            the_port_ref: *mut IoNotificationPortRef,
            callback: IoServiceInterestCallback,
            notifier: *mut IoObject,
        ) -> IoConnect;

        pub(super) fn IODeregisterForSystemPower(notifier: *mut IoObject) -> IoReturn;

        pub(super) fn IOAllowPowerChange(
            kernel_port: IoConnect,
            notification_id: isize,
        ) -> IoReturn;

        pub(super) fn IONotificationPortGetRunLoopSource(
            notify: IoNotificationPortRef,
        ) -> CfRunLoopSourceRef;

        pub(super) fn IONotificationPortDestroy(notify: IoNotificationPortRef);

        pub(super) fn IOServiceClose(connect: IoConnect) -> IoReturn;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    struct FakePowerSessionRuntime {
        start_at_login: bool,
        stops: Cell<usize>,
        starts: Cell<usize>,
    }

    impl PowerSessionRuntime for FakePowerSessionRuntime {
        fn stop_session(&self) -> Result<(), String> {
            self.stops.set(self.stops.get() + 1);
            Ok(())
        }

        fn start_at_login_enabled(&self) -> Result<bool, String> {
            Ok(self.start_at_login)
        }

        fn start_session(&self) -> Result<(), String> {
            self.starts.set(self.starts.get() + 1);
            Ok(())
        }
    }

    #[test]
    fn will_sleep_always_stops_session() {
        let runtime = FakePowerSessionRuntime {
            start_at_login: false,
            ..FakePowerSessionRuntime::default()
        };

        handle_system_will_sleep(&runtime).expect("will-sleep should stop session");

        assert_eq!(runtime.stops.get(), 1);
        assert_eq!(runtime.starts.get(), 0);
    }

    #[test]
    fn did_wake_starts_session_when_start_at_login_enabled() {
        let runtime = FakePowerSessionRuntime {
            start_at_login: true,
            ..FakePowerSessionRuntime::default()
        };

        handle_system_did_wake(&runtime).expect("did-wake should start session");

        assert_eq!(runtime.starts.get(), 1);
        assert_eq!(runtime.stops.get(), 0);
    }

    #[test]
    fn did_wake_does_not_start_session_when_start_at_login_disabled() {
        let runtime = FakePowerSessionRuntime {
            start_at_login: false,
            ..FakePowerSessionRuntime::default()
        };

        handle_system_did_wake(&runtime).expect("did-wake should leave session inactive");

        assert_eq!(runtime.starts.get(), 0);
        assert_eq!(runtime.stops.get(), 0);
    }

    #[test]
    fn message_constants_match_iokit_common_msg() {
        assert_eq!(iokit::K_IO_MESSAGE_CAN_SYSTEM_SLEEP, 0xE000_0270);
        assert_eq!(iokit::K_IO_MESSAGE_SYSTEM_WILL_SLEEP, 0xE000_0280);
        assert_eq!(iokit::K_IO_MESSAGE_SYSTEM_HAS_POWERED_ON, 0xE000_0300);
    }
}
