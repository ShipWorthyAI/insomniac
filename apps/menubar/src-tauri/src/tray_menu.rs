use std::collections::HashMap;

use insomniac_core::config::Config;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{App, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::state::status_menu::StatusMenuItems;
use crate::state::{
    BlinkMetricMenuItems, MENU_ACTIVE, MENU_ALLOW_DISPLAY_SLEEP, MENU_AVERAGE_BLINKS,
    MENU_BLINKING_IN, MENU_DRY_RUN, MENU_INTERVAL_1, MENU_INTERVAL_3, MENU_INTERVAL_5,
    MENU_INTERVAL_10, MENU_INTERVAL_15, MENU_RUNNING_FOR, MENU_SESSION_BLINKS, MENU_SESSION_HEADER,
    MENU_SETTINGS_HEADER, MENU_START_AT_LOGIN, MENU_TOTAL_BLINKS, MENU_VERBOSE, TrayMenuItems,
};

pub(crate) fn build(app: &App, cfg: &Config) -> tauri::Result<(Menu<Wry>, TrayMenuItems)> {
    let running_for_item =
        MenuItem::with_id(app, MENU_RUNNING_FOR, "Running for --", false, None::<&str>)?;
    let blinking_in_item =
        MenuItem::with_id(app, MENU_BLINKING_IN, "Blinking in --", false, None::<&str>)?;
    let status_separator = PredefinedMenuItem::separator(app)?;
    let session_header =
        MenuItem::with_id(app, MENU_SESSION_HEADER, "Session", false, None::<&str>)?;
    let settings_header =
        MenuItem::with_id(app, MENU_SETTINGS_HEADER, "Settings", false, None::<&str>)?;
    let session_blinks_item = MenuItem::with_id(
        app,
        MENU_SESSION_BLINKS,
        "Session Blinks: 0",
        false,
        None::<&str>,
    )?;
    let total_blinks_item = MenuItem::with_id(
        app,
        MENU_TOTAL_BLINKS,
        "All-time Blinks: 0",
        false,
        None::<&str>,
    )?;
    let average_blinks_item = MenuItem::with_id(
        app,
        MENU_AVERAGE_BLINKS,
        "Average per session: 0.00",
        false,
        None::<&str>,
    )?;
    let active_item = MenuItem::with_id(app, MENU_ACTIVE, "Start", true, None::<&str>)?;
    let dry_run_item = CheckMenuItem::with_id(
        app,
        MENU_DRY_RUN,
        "Dry Run",
        true,
        cfg.dry_run,
        None::<&str>,
    )?;
    let verbose_item = CheckMenuItem::with_id(
        app,
        MENU_VERBOSE,
        "Verbose logging",
        true,
        cfg.verbose,
        None::<&str>,
    )?;
    let start_at_login_item = CheckMenuItem::with_id(
        app,
        MENU_START_AT_LOGIN,
        "Start at login",
        true,
        app.handle().autolaunch().is_enabled().unwrap_or(false),
        None::<&str>,
    )?;
    let allow_display_sleep_item = CheckMenuItem::with_id(
        app,
        MENU_ALLOW_DISPLAY_SLEEP,
        "Allow display sleep",
        true,
        cfg.allow_display_sleep,
        None::<&str>,
    )?;

    let interval_1 = CheckMenuItem::with_id(
        app,
        MENU_INTERVAL_1,
        "1 minute",
        true,
        cfg.interval_minutes == 1,
        None::<&str>,
    )?;
    let interval_3 = CheckMenuItem::with_id(
        app,
        MENU_INTERVAL_3,
        "3 minutes",
        true,
        cfg.interval_minutes == 3,
        None::<&str>,
    )?;
    let interval_5 = CheckMenuItem::with_id(
        app,
        MENU_INTERVAL_5,
        "5 minutes",
        true,
        cfg.interval_minutes == 5,
        None::<&str>,
    )?;
    let interval_10 = CheckMenuItem::with_id(
        app,
        MENU_INTERVAL_10,
        "10 minutes",
        true,
        cfg.interval_minutes == 10,
        None::<&str>,
    )?;
    let interval_15 = CheckMenuItem::with_id(
        app,
        MENU_INTERVAL_15,
        "15 minutes",
        true,
        cfg.interval_minutes == 15,
        None::<&str>,
    )?;

    let interval_submenu = Submenu::with_id_and_items(
        app,
        "interval",
        "Blink Interval",
        true,
        &[
            &interval_1,
            &interval_3,
            &interval_5,
            &interval_10,
            &interval_15,
        ],
    )?;

    let usage_submenu = Submenu::with_id_and_items(
        app,
        "usage",
        "Usage",
        true,
        &[
            &session_blinks_item,
            &total_blinks_item,
            &average_blinks_item,
        ],
    )?;

    let developer_submenu = Submenu::with_id_and_items(
        app,
        "developer",
        "Developer",
        true,
        &[&dry_run_item, &verbose_item],
    )?;
    let separator_b = PredefinedMenuItem::separator(app)?;
    let separator_c = PredefinedMenuItem::separator(app)?;
    let quit_item = PredefinedMenuItem::quit(app, Some("Quit"))?;

    let tray_menu = Menu::with_items(
        app,
        &[
            &session_header,
            &active_item,
            &usage_submenu,
            &separator_b,
            &settings_header,
            &interval_submenu,
            &start_at_login_item,
            &allow_display_sleep_item,
            &separator_c,
            &developer_submenu,
            &quit_item,
        ],
    )?;

    let mut interval_items = HashMap::new();
    interval_items.insert(1, interval_1);
    interval_items.insert(3, interval_3);
    interval_items.insert(5, interval_5);
    interval_items.insert(10, interval_10);
    interval_items.insert(15, interval_15);

    let menu_items = TrayMenuItems {
        status_items: StatusMenuItems::new(running_for_item, blinking_in_item, status_separator),
        blink_metric_items: BlinkMetricMenuItems {
            session_blinks: session_blinks_item,
            total_blinks: total_blinks_item,
            average_blinks: average_blinks_item,
        },
        active_item,
        dry_run_item,
        verbose_item,
        start_at_login_item,
        allow_display_sleep_item,
        interval_items,
    };

    Ok((tray_menu, menu_items))
}
