use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tauri::AppHandle;

use super::AppState;

pub(super) struct CountdownTicker {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl CountdownTicker {
    pub(super) fn new() -> Self {
        Self {
            stop: None,
            thread: None,
        }
    }

    pub(super) fn start(&mut self, app: AppHandle) {
        self.start_with_tick(move || {
            let _ = AppState::request_apply_ui_state(&app);
        });
    }

    fn start_with_tick<F>(&mut self, tick: F)
    where
        F: Fn() + Send + 'static,
    {
        self.stop();

        let (stop, worker_stop) = mpsc::channel();
        let handle = thread::spawn(move || {
            loop {
                tick();
                match worker_stop.recv_timeout(Duration::from_secs(1)) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        });

        self.stop = Some(stop);
        self.thread = Some(handle);
    }

    #[cfg(test)]
    pub(super) fn start_for_test<F>(&mut self, tick: F)
    where
        F: Fn() + Send + 'static,
    {
        self.start_with_tick(tick);
    }

    #[cfg(test)]
    pub(super) fn is_running(&self) -> bool {
        self.thread.is_some()
    }

    pub(super) fn stop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}
