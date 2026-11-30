#[cfg(not(target_os = "macos"))]
compile_error!("insomniac-menubar is macOS-only");

mod config_store;
mod diagnostics;
mod menu;
mod state;
mod tray_menu;

use state::power_events::SystemPowerObserver;
use state::{AppState, TrayIcons};
use tauri::image::Image;
use tauri::tray::TrayIconBuilder;
use tauri::{ActivationPolicy, Manager};
use tauri_plugin_autostart::ManagerExt;

const STARTED_AT_LOGIN_ARG: &str = "--started-at-login";

trait LoginStartupRuntime {
    fn start_at_login_enabled(&self) -> Result<bool, String>;
    fn refresh_start_at_login(&self) -> Result<(), String>;
    fn start_session(&self) -> Result<(), String>;
}

fn initialize_login_startup(
    runtime: &impl LoginStartupRuntime,
    args: impl IntoIterator<Item = impl AsRef<str>>,
) -> Result<(), String> {
    if !runtime.start_at_login_enabled()? {
        return Ok(());
    }

    // Re-enable to rewrite registrations created by older versions without the
    // login-launch marker.
    runtime.refresh_start_at_login()?;

    if args
        .into_iter()
        .any(|arg| arg.as_ref() == STARTED_AT_LOGIN_ARG)
    {
        runtime.start_session()?;
    }

    Ok(())
}

struct TauriLoginStartupRuntime<'a> {
    app: &'a tauri::App,
}

impl LoginStartupRuntime for TauriLoginStartupRuntime<'_> {
    fn start_at_login_enabled(&self) -> Result<bool, String> {
        self.app
            .autolaunch()
            .is_enabled()
            .map_err(|e| e.to_string())
    }

    fn refresh_start_at_login(&self) -> Result<(), String> {
        self.app.autolaunch().enable().map_err(|e| e.to_string())
    }

    fn start_session(&self) -> Result<(), String> {
        self.app
            .state::<AppState>()
            .set_active(self.app.handle(), true)
    }
}

fn handle_run_event(event: &tauri::RunEvent, on_exit: impl FnOnce()) {
    if matches!(event, tauri::RunEvent::Exit) {
        on_exit();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    diagnostics::install_panic_hook();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _argv, _cwd| {
            log::info!("Insomniac is already running; ignoring second launch");
        }))
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![STARTED_AT_LOGIN_ARG]),
        ))
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                app.handle()
                    .set_activation_policy(ActivationPolicy::Accessory)?;
                app.handle().set_dock_visibility(false)?;
            }

            let cfg = config_store::load();
            log::info!(
                "Loaded config (interval: {} min, dry_run: {}, verbose: {})",
                cfg.interval_minutes,
                cfg.dry_run,
                cfg.verbose
            );

            let icons = TrayIcons {
                inactive: Image::from_bytes(include_bytes!("../icons/tray-inactive.png"))?,
                active: Image::from_bytes(include_bytes!("../icons/tray-active.png"))?,
                blink_closing: Image::from_bytes(include_bytes!("../icons/tray-blink-01.png"))?,
                blink_closed: Image::from_bytes(include_bytes!("../icons/tray-blink-02.png"))?,
                blink_opening: Image::from_bytes(include_bytes!("../icons/tray-blink-03.png"))?,
            };

            let (tray_menu, menu_items) = tray_menu::build(app, &cfg)?;

            let tray = TrayIconBuilder::with_id("main")
                .icon(icons.inactive.clone())
                .icon_as_template(true)
                .menu(&tray_menu)
                .tooltip("Insomniac")
                .on_menu_event({
                    let app_handle = app.handle().clone();
                    move |_app, event| {
                        if let Err(err) = menu::handle_menu_event(&app_handle, event.id().as_ref())
                        {
                            log::error!("menu handler error: {err}");
                        }
                    }
                })
                .build(app)?;

            let app_state = AppState::new(tray, tray_menu, menu_items, icons);
            {
                let mut config = app_state
                    .config
                    .lock()
                    .map_err(|_| std::io::Error::other("config lock poisoned"))?;
                *config = cfg;
            }
            app_state.apply_ui_state(app.handle())?;
            app.manage(app_state);

            initialize_login_startup(&TauriLoginStartupRuntime { app }, std::env::args())
                .map_err(std::io::Error::other)?;

            let power_observer = SystemPowerObserver::install(app.handle().clone())
                .map_err(std::io::Error::other)?;
            app.manage(power_observer);

            Ok(())
        })
        .build(tauri::generate_context!())
        // SAFE-EXPECT: this is the Tauri process boundary; startup failure is unrecoverable here.
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        handle_run_event(&event, || {
            app_handle.state::<AppState>().stop_engine();
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeLoginStartupRuntime {
        enabled: bool,
        refreshes: std::cell::Cell<usize>,
        session_starts: std::cell::Cell<usize>,
    }

    impl FakeLoginStartupRuntime {
        fn new(enabled: bool) -> Self {
            Self {
                enabled,
                refreshes: std::cell::Cell::new(0),
                session_starts: std::cell::Cell::new(0),
            }
        }
    }

    impl LoginStartupRuntime for FakeLoginStartupRuntime {
        fn start_at_login_enabled(&self) -> Result<bool, String> {
            Ok(self.enabled)
        }

        fn refresh_start_at_login(&self) -> Result<(), String> {
            self.refreshes.set(self.refreshes.get() + 1);
            Ok(())
        }

        fn start_session(&self) -> Result<(), String> {
            self.session_starts.set(self.session_starts.get() + 1);
            Ok(())
        }
    }

    #[test]
    fn login_item_launch_starts_session_when_enabled() {
        let runtime = FakeLoginStartupRuntime::new(true);

        initialize_login_startup(&runtime, ["insomniac-menubar", STARTED_AT_LOGIN_ARG])
            .expect("login startup should initialize");

        assert_eq!(runtime.refreshes.get(), 1);
        assert_eq!(runtime.session_starts.get(), 1);
    }

    #[test]
    fn manual_launch_refreshes_existing_registration_without_starting_session() {
        let runtime = FakeLoginStartupRuntime::new(true);

        initialize_login_startup(&runtime, ["insomniac-menubar"])
            .expect("manual startup should initialize");

        assert_eq!(runtime.refreshes.get(), 1);
        assert_eq!(runtime.session_starts.get(), 0);
    }

    #[test]
    fn disabled_login_startup_neither_refreshes_nor_starts_session() {
        let runtime = FakeLoginStartupRuntime::new(false);

        initialize_login_startup(&runtime, ["insomniac-menubar", STARTED_AT_LOGIN_ARG])
            .expect("disabled startup should initialize");

        assert_eq!(runtime.refreshes.get(), 0);
        assert_eq!(runtime.session_starts.get(), 0);
    }

    #[test]
    fn run_event_exit_invokes_shutdown_callback() {
        let mut stopped = false;

        handle_run_event(&tauri::RunEvent::Exit, || {
            stopped = true;
        });

        assert!(stopped);
    }

    #[test]
    fn non_exit_run_event_does_not_invoke_shutdown_callback() {
        let mut stopped = false;

        handle_run_event(&tauri::RunEvent::Ready, || {
            stopped = true;
        });

        assert!(!stopped);
    }
}
