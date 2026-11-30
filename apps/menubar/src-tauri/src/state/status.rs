use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const RUNNING_FOR_INACTIVE: &str = "Running for --";
const BLINKING_IN_INACTIVE: &str = "Blinking in --";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StatusRowVisibility {
    Hidden,
    RunningOnly,
    Both,
}

pub(super) struct StatusRowLabels {
    pub(super) running_for: String,
    pub(super) blinking_in: String,
    pub(super) visibility: StatusRowVisibility,
}

pub(super) struct StatusDisplay {
    active: AtomicBool,
    session_blinks: AtomicU64,
    interval: Mutex<Duration>,
    session_started_at: Mutex<Option<Instant>>,
    next_blink_at: Mutex<Option<Instant>>,
    error: Mutex<Option<String>>,
}

impl StatusDisplay {
    pub(super) fn new() -> Self {
        Self {
            active: AtomicBool::new(false),
            session_blinks: AtomicU64::new(0),
            interval: Mutex::new(Duration::from_secs(0)),
            session_started_at: Mutex::new(None),
            next_blink_at: Mutex::new(None),
            error: Mutex::new(None),
        }
    }

    pub(super) fn set_running_with_session_start(
        &self,
        interval: Duration,
        session_started_at: Option<Instant>,
    ) {
        if session_started_at.is_none() {
            self.session_blinks.store(0, Ordering::Relaxed);
        }
        self.set_running_since(interval, session_started_at.unwrap_or_else(Instant::now));
    }

    pub(super) fn set_running_since(&self, interval: Duration, started_at: Instant) {
        if let Ok(mut guard) = self.interval.lock() {
            *guard = interval;
        }
        if let Ok(mut guard) = self.error.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.session_started_at.lock() {
            *guard = Some(started_at);
        }
        self.reset_countdown();
        self.active.store(true, Ordering::SeqCst);
    }

    pub(super) fn set_stopped(&self) {
        self.active.store(false, Ordering::SeqCst);
        if let Ok(mut guard) = self.session_started_at.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.next_blink_at.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.error.lock() {
            *guard = None;
        }
    }

    pub(super) fn reset_countdown(&self) {
        let interval = self
            .interval
            .lock()
            .map(|guard| *guard)
            .unwrap_or(Duration::from_secs(0));
        if let Ok(mut guard) = self.next_blink_at.lock() {
            *guard = Some(Instant::now() + interval);
        }
    }

    pub(super) fn set_error(&self, message: String) {
        if let Ok(mut guard) = self.error.lock() {
            *guard = Some(message);
        }
    }

    pub(super) fn record_blink(&self) {
        self.session_blinks.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn session_blinks(&self) -> u64 {
        self.session_blinks.load(Ordering::Relaxed)
    }

    pub(super) fn row_labels(&self) -> StatusRowLabels {
        self.row_labels_at(Instant::now())
    }

    fn row_labels_at(&self, now: Instant) -> StatusRowLabels {
        if let Some(message) = self.error.lock().ok().and_then(|guard| guard.clone()) {
            return StatusRowLabels {
                running_for: format!("Error: {message}"),
                blinking_in: String::new(),
                visibility: StatusRowVisibility::RunningOnly,
            };
        }

        if !self.active.load(Ordering::SeqCst) {
            return inactive_row_labels();
        }

        let elapsed = self.session_elapsed_at(now);

        match (
            elapsed,
            self.next_blink_at.lock().ok().and_then(|guard| *guard),
        ) {
            (Some(elapsed), Some(deadline)) => {
                let remaining = deadline.saturating_duration_since(now);
                StatusRowLabels {
                    running_for: format!("Running for {}", format_hms(elapsed)),
                    blinking_in: format!("Blinking in {}", format_minutes_seconds(remaining)),
                    visibility: StatusRowVisibility::Both,
                }
            }
            (Some(elapsed), None) => StatusRowLabels {
                running_for: format!("Running for {}", format_hms(elapsed)),
                blinking_in: BLINKING_IN_INACTIVE.to_string(),
                visibility: StatusRowVisibility::Both,
            },
            (None, Some(deadline)) => {
                let remaining = deadline.saturating_duration_since(now);
                StatusRowLabels {
                    running_for: RUNNING_FOR_INACTIVE.to_string(),
                    blinking_in: format!("Blinking in {}", format_minutes_seconds(remaining)),
                    visibility: StatusRowVisibility::Both,
                }
            }
            (None, None) => inactive_row_labels(),
        }
    }

    pub(super) fn session_started_at(&self) -> Option<Instant> {
        if !self.active.load(Ordering::SeqCst) {
            return None;
        }
        self.session_started_at.lock().ok().and_then(|guard| *guard)
    }

    fn session_elapsed_at(&self, now: Instant) -> Option<Duration> {
        if !self.active.load(Ordering::SeqCst) {
            return None;
        }
        self.session_started_at
            .lock()
            .ok()
            .and_then(|guard| *guard)
            .map(|started_at| now.saturating_duration_since(started_at))
    }
}

fn format_hms(elapsed: Duration) -> String {
    let total_secs = elapsed.as_secs();
    let hours = total_secs / 3_600;
    let mins = (total_secs / 60) % 60;
    let secs = total_secs % 60;
    format!("{hours}:{mins:02}:{secs:02}")
}

fn format_minutes_seconds(elapsed: Duration) -> String {
    let total_secs = elapsed.as_secs();
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins}:{secs:02}")
}

fn inactive_row_labels() -> StatusRowLabels {
    StatusRowLabels {
        running_for: String::new(),
        blinking_in: String::new(),
        visibility: StatusRowVisibility::Hidden,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_active_status_rows() {
        let display = StatusDisplay::new();
        let now = Instant::now();

        display.set_running_since(Duration::from_secs(180), now - Duration::from_secs(125));
        *display.next_blink_at.lock().unwrap() = Some(now + Duration::from_secs(42));

        let labels = display.row_labels_at(now);

        assert_eq!(labels.visibility, StatusRowVisibility::Both);
        assert_eq!(labels.running_for, "Running for 0:02:05");
        assert_eq!(labels.blinking_in, "Blinking in 0:42");
    }

    #[test]
    fn hides_inactive_status_rows() {
        let display = StatusDisplay::new();

        let labels = display.row_labels_at(Instant::now());

        assert_eq!(labels.visibility, StatusRowVisibility::Hidden);
        assert_eq!(labels.running_for, "");
        assert_eq!(labels.blinking_in, "");
    }

    #[test]
    fn clears_active_session_elapsed_when_stopped() {
        let display = StatusDisplay::new();
        let now = Instant::now();

        display.set_running_since(Duration::from_secs(60), now);
        *display.next_blink_at.lock().unwrap() = Some(now + Duration::from_secs(60));
        let active_labels = display.row_labels_at(now);
        assert_eq!(active_labels.running_for, "Running for 0:00:00");
        assert_eq!(active_labels.blinking_in, "Blinking in 1:00");

        display.set_stopped();
        let stopped_labels = display.row_labels();
        assert_eq!(stopped_labels.visibility, StatusRowVisibility::Hidden);
        assert_eq!(stopped_labels.running_for, "");
        assert_eq!(stopped_labels.blinking_in, "");
    }

    #[test]
    fn preserves_active_session_elapsed_when_running_config_changes() {
        let display = StatusDisplay::new();
        let started_at = Instant::now() - Duration::from_secs(125);

        display.set_running_since(Duration::from_secs(180), started_at);

        assert_eq!(
            display.session_elapsed_at(started_at + Duration::from_secs(125)),
            Some(Duration::from_secs(125))
        );
    }

    #[test]
    fn records_session_blinks_when_blink_occurs() {
        let display = StatusDisplay::new();

        display.record_blink();
        display.record_blink();

        assert_eq!(display.session_blinks(), 2);
    }

    #[test]
    fn resets_session_blinks_when_new_session_starts() {
        let display = StatusDisplay::new();

        display.record_blink();
        display.set_running_with_session_start(Duration::from_secs(180), None);

        assert_eq!(display.session_blinks(), 0);
    }

    #[test]
    fn preserves_session_blinks_when_running_config_changes() {
        let display = StatusDisplay::new();

        display.set_running_with_session_start(Duration::from_secs(180), None);
        let session_started_at = display.session_started_at();
        display.record_blink();
        display.record_blink();
        display.set_running_with_session_start(Duration::from_secs(300), session_started_at);

        assert_eq!(display.session_blinks(), 2);
    }

    #[test]
    fn session_blinks_do_not_change_status_text() {
        let display = StatusDisplay::new();
        let now = Instant::now();

        display.set_running_since(Duration::from_secs(180), now - Duration::from_secs(125));
        *display.next_blink_at.lock().unwrap() = Some(now + Duration::from_secs(42));
        let labels_before = display.row_labels_at(now);

        display.record_blink();

        let labels_after = display.row_labels_at(now);
        assert_eq!(labels_after.running_for, labels_before.running_for);
        assert_eq!(labels_after.blinking_in, labels_before.blinking_in);
    }
}
