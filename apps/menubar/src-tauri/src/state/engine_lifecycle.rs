use std::sync::Mutex;

use insomniac_core::runtime_status;
use tauri::{AppHandle, Manager};

use super::countdown_ticker::CountdownTicker;
use super::engine_generation::EngineGeneration;
use super::keep_awake;
use super::status::StatusDisplay;
use super::{AppState, WorkerEngineExit};

impl AppState {
    pub fn stop_engine(&self) {
        cleanup_worker_engine_resources(&self.keep_awake, &self.countdown_ticker);

        if let Some(handle) = self.engine.lock().ok().and_then(|mut guard| guard.take()) {
            handle.stop();
            handle.join();
        }

        apply_worker_engine_exit_status(&self.status_display, WorkerEngineExit::Stopped);
        self.cancel_tray_blink();
        let _ = runtime_status::clear_status();
    }

    pub(super) fn request_cleanup_after_worker_engine_exit(
        app: &AppHandle,
        generation: EngineGeneration,
        exit: WorkerEngineExit,
    ) -> Result<(), String> {
        let app_for_ui = app.clone();
        app.run_on_main_thread(move || {
            let state = app_for_ui.state::<AppState>();
            state.cleanup_after_worker_engine_exit(generation, exit);
            if let Err(err) = state.apply_ui_state(&app_for_ui) {
                log::error!("failed to apply menubar UI state after engine exit: {err}");
            }
        })
        .map_err(|e| e.to_string())
    }

    fn cleanup_after_worker_engine_exit(
        &self,
        generation: EngineGeneration,
        exit: WorkerEngineExit,
    ) {
        if !self.is_current_engine_generation(generation) {
            return;
        }

        cleanup_worker_engine_resources(&self.keep_awake, &self.countdown_ticker);
        if let Ok(mut guard) = self.engine.lock() {
            let _ = guard.take();
        } else {
            log::error!("failed to clear engine handle after worker exit: engine lock poisoned");
        }
        apply_worker_engine_exit_status(&self.status_display, exit);
        self.cancel_tray_blink();
        let _ = runtime_status::clear_status();
    }

    pub fn restart_engine_if_running(&self, app: &AppHandle) -> Result<(), String> {
        let running = self
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?
            .as_ref()
            .is_some_and(|handle| handle.is_running());
        if running {
            let session_started_at = self.status_display.session_started_at();
            self.stop_engine();
            self.start_engine_with_session_start(app, session_started_at)?;
        }
        Ok(())
    }

    pub(super) fn next_engine_generation(&self) -> Result<EngineGeneration, String> {
        let mut guard = self
            .engine_generation
            .lock()
            .map_err(|_| "engine_generation lock poisoned".to_string())?;
        Ok(guard.advance())
    }

    fn is_current_engine_generation(&self, generation: EngineGeneration) -> bool {
        self.engine_generation
            .lock()
            .is_ok_and(|guard| guard.is_current(generation))
    }
}

pub(super) fn cleanup_worker_engine_resources<A>(
    keep_awake: &Mutex<keep_awake::SystemIdleKeepAwake<A>>,
    countdown_ticker: &Mutex<CountdownTicker>,
) where
    A: keep_awake::PowerAssertionApi,
{
    keep_awake::stop(keep_awake);

    match countdown_ticker.lock() {
        Ok(mut ticker) => ticker.stop(),
        Err(_) => log::error!("failed to stop countdown ticker: countdown_ticker lock poisoned"),
    }
}

pub(super) fn apply_worker_engine_exit_status(
    status_display: &StatusDisplay,
    exit: WorkerEngineExit,
) {
    match exit {
        WorkerEngineExit::Error(message) => status_display.set_error(message),
        WorkerEngineExit::Stopped => status_display.set_stopped(),
    }
}
