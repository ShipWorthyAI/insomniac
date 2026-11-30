use std::thread;
use std::time::Duration;

use tauri::image::Image;
use tauri::{AppHandle, Manager};

use super::{AppState, TrayIcons};

const BLINK_TOTAL_MS: u64 = 800;
const BLINK_FRAME_STEP_MS: u64 = 200;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BlinkFrame {
    Closing,
    Closed,
    Opening,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct BlinkGeneration(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BlinkTimerAction {
    Show(BlinkFrame),
    Finish,
}

pub(super) struct BlinkAnimation {
    generation: BlinkGeneration,
    frame: Option<BlinkFrame>,
}

impl BlinkAnimation {
    pub(super) const fn new() -> Self {
        Self {
            generation: BlinkGeneration(0),
            frame: None,
        }
    }

    fn start(&mut self) -> BlinkGeneration {
        self.generation = BlinkGeneration(self.generation.0.wrapping_add(1));
        self.frame = Some(BlinkFrame::Closing);
        self.generation
    }

    fn show_frame(&mut self, generation: BlinkGeneration, frame: BlinkFrame) -> bool {
        if generation != self.generation {
            return false;
        }
        self.frame = Some(frame);
        true
    }

    fn finish(&mut self, generation: BlinkGeneration) -> bool {
        if generation != self.generation {
            return false;
        }
        self.frame = None;
        true
    }

    fn cancel(&mut self) {
        self.generation = BlinkGeneration(self.generation.0.wrapping_add(1));
        self.frame = None;
    }

    pub(super) const fn current_frame(&self) -> Option<BlinkFrame> {
        self.frame
    }
}

impl AppState {
    pub fn request_start_tray_blink(app: &AppHandle) -> Result<(), String> {
        let app_for_ui = app.clone();
        app.run_on_main_thread(move || {
            let state = app_for_ui.state::<AppState>();
            match state.start_tray_blink(&app_for_ui) {
                Ok(generation) => schedule_blink_timers(&app_for_ui, generation),
                Err(err) => log::error!("failed to start tray blink: {err}"),
            }
        })
        .map_err(|e| e.to_string())
    }

    pub(super) fn cancel_tray_blink(&self) {
        if let Ok(mut animation) = self.blink_animation.lock() {
            animation.cancel();
        }
    }

    pub(super) fn update_tray_icon(&self, active: bool) -> Result<(), String> {
        let icon = self.current_tray_icon(active)?;
        self.tray.set_icon(Some(icon)).map_err(|e| e.to_string())?;
        self.tray
            .set_icon_as_template(true)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn start_tray_blink(&self, app: &AppHandle) -> Result<BlinkGeneration, String> {
        let generation = {
            let mut animation = self
                .blink_animation
                .lock()
                .map_err(|_| "blink_animation lock poisoned".to_string())?;
            animation.start()
        };
        self.apply_ui_state(app)?;
        Ok(generation)
    }

    fn apply_tray_blink_timer(
        &self,
        app: &AppHandle,
        generation: BlinkGeneration,
        action: BlinkTimerAction,
    ) -> Result<(), String> {
        let changed = {
            let mut animation = self
                .blink_animation
                .lock()
                .map_err(|_| "blink_animation lock poisoned".to_string())?;
            match action {
                BlinkTimerAction::Show(frame) => animation.show_frame(generation, frame),
                BlinkTimerAction::Finish => animation.finish(generation),
            }
        };
        if changed {
            self.apply_ui_state(app)?;
        }
        Ok(())
    }

    fn current_tray_icon(&self, active: bool) -> Result<Image<'static>, String> {
        if !active {
            return Ok(self.icons.inactive.clone());
        }
        let frame = self
            .blink_animation
            .lock()
            .map_err(|_| "blink_animation lock poisoned".to_string())?
            .current_frame();
        Ok(match frame {
            Some(frame) => self.icons.blink_icon(frame),
            None => self.icons.active.clone(),
        })
    }

    fn request_apply_tray_blink_timer(
        app: &AppHandle,
        generation: BlinkGeneration,
        action: BlinkTimerAction,
    ) -> Result<(), String> {
        let app_for_ui = app.clone();
        app.run_on_main_thread(move || {
            let state = app_for_ui.state::<AppState>();
            if let Err(err) = state.apply_tray_blink_timer(&app_for_ui, generation, action) {
                log::error!("failed to apply tray blink frame: {err}");
            }
        })
        .map_err(|e| e.to_string())
    }
}

impl TrayIcons {
    fn blink_icon(&self, frame: BlinkFrame) -> Image<'static> {
        match frame {
            BlinkFrame::Closing => self.blink_closing.clone(),
            BlinkFrame::Closed => self.blink_closed.clone(),
            BlinkFrame::Opening => self.blink_opening.clone(),
        }
    }
}

fn schedule_blink_timers(app: &AppHandle, generation: BlinkGeneration) {
    for (delay_ms, action) in [
        (
            BLINK_FRAME_STEP_MS,
            BlinkTimerAction::Show(BlinkFrame::Closed),
        ),
        (
            BLINK_FRAME_STEP_MS * 2,
            BlinkTimerAction::Show(BlinkFrame::Opening),
        ),
        (BLINK_TOTAL_MS, BlinkTimerAction::Finish),
    ] {
        spawn_blink_timer(
            app.clone(),
            generation,
            action,
            Duration::from_millis(delay_ms),
        );
    }
}

fn spawn_blink_timer(
    app: AppHandle,
    generation: BlinkGeneration,
    action: BlinkTimerAction,
    delay: Duration,
) {
    if let Err(err) = thread::Builder::new()
        .name("insomniac-tray-blink".to_string())
        .spawn(move || {
            thread::sleep(delay);
            if let Err(err) = AppState::request_apply_tray_blink_timer(&app, generation, action) {
                log::error!("failed to request tray blink frame: {err}");
            }
        })
    {
        log::error!("failed to spawn tray blink timer: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blink_animation_starts_with_closing_frame() {
        let mut animation = BlinkAnimation::new();

        let generation = animation.start();

        assert_eq!(generation, BlinkGeneration(1));
        assert_eq!(animation.current_frame(), Some(BlinkFrame::Closing));
    }

    #[test]
    fn blink_animation_ignores_stale_frame_after_overlap() {
        let mut animation = BlinkAnimation::new();
        let stale = animation.start();
        let current = animation.start();

        let changed = animation.show_frame(stale, BlinkFrame::Closed);

        assert!(!changed);
        assert_eq!(animation.current_frame(), Some(BlinkFrame::Closing));
        assert!(animation.show_frame(current, BlinkFrame::Closed));
        assert_eq!(animation.current_frame(), Some(BlinkFrame::Closed));
    }

    #[test]
    fn blink_animation_ignores_stale_finish_after_overlap() {
        let mut animation = BlinkAnimation::new();
        let stale = animation.start();
        let current = animation.start();

        let changed = animation.finish(stale);

        assert!(!changed);
        assert_eq!(animation.current_frame(), Some(BlinkFrame::Closing));
        assert!(animation.finish(current));
        assert_eq!(animation.current_frame(), None);
    }

    #[test]
    fn blink_animation_cancel_invalidates_pending_timer_actions() {
        let mut animation = BlinkAnimation::new();
        let generation = animation.start();

        animation.cancel();

        assert_eq!(animation.current_frame(), None);
        assert!(!animation.show_frame(generation, BlinkFrame::Closed));
        assert!(!animation.finish(generation));
    }
}
