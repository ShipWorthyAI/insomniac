use insomniac_core::config;

#[test]
fn defaults_disable_dry_run() {
    assert!(!config::defaults().dry_run);
}

#[test]
fn defaults_allow_display_sleep() {
    assert!(config::defaults().allow_display_sleep);
}
