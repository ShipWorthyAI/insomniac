//! User idle-time detection for pausing blink cycles while the user is active.

/// Seconds since the last keyboard, mouse, or other user input.
pub trait IdleApi: Send {
    fn seconds_since_last_input(&self) -> f64;
}

/// Returns whether a blink cycle should be skipped because the user is still active.
pub fn should_pause_for_activity(idle_seconds: f64, threshold_seconds: u32) -> bool {
    threshold_seconds > 0 && idle_seconds < f64::from(threshold_seconds)
}

#[cfg(target_os = "macos")]
pub struct SystemIdle;

#[cfg(target_os = "macos")]
impl SystemIdle {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "macos")]
impl Default for SystemIdle {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "macos")]
impl IdleApi for SystemIdle {
    fn seconds_since_last_input(&self) -> f64 {
        // Combined session state + any input event type (kCGAnyInputEventType).
        unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) }
    }
}

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
}

#[cfg(test)]
pub struct MockIdle {
    pub seconds: f64,
}

#[cfg(test)]
impl IdleApi for MockIdle {
    fn seconds_since_last_input(&self) -> f64 {
        self.seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_when_user_active_within_threshold() {
        assert!(should_pause_for_activity(5.0, 60));
        assert!(should_pause_for_activity(59.9, 60));
    }

    #[test]
    fn do_not_pause_when_idle_longer_than_threshold() {
        assert!(!should_pause_for_activity(60.0, 60));
        assert!(!should_pause_for_activity(120.0, 60));
    }

    #[test]
    fn disabled_when_threshold_is_zero() {
        assert!(!should_pause_for_activity(0.0, 0));
        assert!(!should_pause_for_activity(5.0, 0));
    }
}
