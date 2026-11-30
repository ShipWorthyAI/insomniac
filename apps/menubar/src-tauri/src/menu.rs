use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::state::{
    AppState, MENU_ACTIVE, MENU_ALLOW_DISPLAY_SLEEP, MENU_DRY_RUN, MENU_INTERVAL_1,
    MENU_INTERVAL_3, MENU_INTERVAL_5, MENU_INTERVAL_10, MENU_INTERVAL_15, MENU_START_AT_LOGIN,
    MENU_VERBOSE,
};

pub(crate) fn handle_menu_event(app: &AppHandle, menu_id: &str) -> Result<(), String> {
    let state = app.state::<AppState>();

    match menu_id {
        MENU_ACTIVE => {
            let should_start = !state
                .engine
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?
                .as_ref()
                .is_some_and(|handle| handle.is_running());
            state.set_active(app, should_start)?;
        }
        MENU_DRY_RUN => {
            let enabled = state.dry_run_item.is_checked().map_err(|e| e.to_string())?;
            state.update_config(app, |cfg| cfg.dry_run = enabled)?;
        }
        MENU_VERBOSE => {
            let enabled = state.verbose_item.is_checked().map_err(|e| e.to_string())?;
            state.update_config(app, |cfg| cfg.verbose = enabled)?;
        }
        MENU_START_AT_LOGIN => {
            let enabled = state
                .start_at_login_item
                .is_checked()
                .map_err(|e| e.to_string())?;
            let mut runtime = TauriStartAtLoginRuntime { app, state: &state };
            apply_start_at_login_toggle(&mut runtime, enabled)?;
        }
        MENU_ALLOW_DISPLAY_SLEEP => {
            let enabled = state
                .allow_display_sleep_item
                .is_checked()
                .map_err(|e| e.to_string())?;
            state.update_config(app, |cfg| cfg.allow_display_sleep = enabled)?;
        }
        MENU_INTERVAL_1 => set_interval(app, 1)?,
        MENU_INTERVAL_3 => set_interval(app, 3)?,
        MENU_INTERVAL_5 => set_interval(app, 5)?,
        MENU_INTERVAL_10 => set_interval(app, 10)?,
        MENU_INTERVAL_15 => set_interval(app, 15)?,
        _ => {}
    }

    Ok(())
}

trait StartAtLoginRuntime {
    fn set_autostart(&mut self, enabled: bool) -> Result<(), String>;
    fn start_session(&mut self) -> Result<(), String>;
    fn apply_ui_state(&mut self) -> Result<(), String>;
}

struct TauriStartAtLoginRuntime<'a> {
    app: &'a AppHandle,
    state: &'a AppState,
}

impl StartAtLoginRuntime for TauriStartAtLoginRuntime<'_> {
    fn set_autostart(&mut self, enabled: bool) -> Result<(), String> {
        set_autostart(self.app, enabled)
    }

    fn start_session(&mut self) -> Result<(), String> {
        self.state.set_active(self.app, true)
    }

    fn apply_ui_state(&mut self) -> Result<(), String> {
        AppState::request_apply_ui_state(self.app)
    }
}

fn apply_start_at_login_toggle(
    runtime: &mut impl StartAtLoginRuntime,
    enabled: bool,
) -> Result<(), String> {
    runtime.set_autostart(enabled)?;
    if enabled {
        runtime.start_session()
    } else {
        runtime.apply_ui_state()
    }
}

fn set_interval(app: &AppHandle, minutes: u32) -> Result<(), String> {
    let state = app.state::<AppState>();
    log::info!("Changing interval to {minutes} min");
    state.update_config(app, |cfg| cfg.interval_minutes = minutes)
}

fn set_autostart(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|e| e.to_string())
    } else {
        manager.disable().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeStartAtLoginRuntime {
        autostart_updates: Vec<bool>,
        session_starts: usize,
        ui_applies: usize,
    }

    impl StartAtLoginRuntime for FakeStartAtLoginRuntime {
        fn set_autostart(&mut self, enabled: bool) -> Result<(), String> {
            self.autostart_updates.push(enabled);
            Ok(())
        }

        fn start_session(&mut self) -> Result<(), String> {
            self.session_starts += 1;
            Ok(())
        }

        fn apply_ui_state(&mut self) -> Result<(), String> {
            self.ui_applies += 1;
            Ok(())
        }
    }

    #[test]
    fn start_at_login_toggle_starts_session_when_enabled() {
        // Given
        let mut runtime = FakeStartAtLoginRuntime::default();

        // When
        apply_start_at_login_toggle(&mut runtime, true)
            .expect("enabled start-at-login toggle should apply");

        // Then
        assert_eq!(runtime.autostart_updates, [true]);
        assert_eq!(runtime.session_starts, 1);
        assert_eq!(runtime.ui_applies, 0);
    }

    #[test]
    fn start_at_login_toggle_does_not_start_session_when_disabled() {
        // Given
        let mut runtime = FakeStartAtLoginRuntime::default();

        // When
        apply_start_at_login_toggle(&mut runtime, false)
            .expect("disabled start-at-login toggle should apply");

        // Then
        assert_eq!(runtime.autostart_updates, [false]);
        assert_eq!(runtime.session_starts, 0);
        assert_eq!(runtime.ui_applies, 1);
    }
}
