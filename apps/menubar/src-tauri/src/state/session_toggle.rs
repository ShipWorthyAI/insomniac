pub(super) const fn session_toggle_label(active: bool) -> &'static str {
    if active { "Stop" } else { "Start" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_toggle_label_reflects_active_state() {
        assert_eq!(session_toggle_label(false), "Start");
        assert_eq!(session_toggle_label(true), "Stop");
    }
}
