use std::collections::HashMap;

use tauri::Wry;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, MenuItem};

use super::blink_metrics::BlinkMetricMenuItems;
use super::status_menu::StatusMenuItems;

type RuntimeCheckMenuItem = CheckMenuItem<Wry>;
type RuntimeMenuItem = MenuItem<Wry>;

pub struct TrayIcons {
    pub active: Image<'static>,
    pub inactive: Image<'static>,
    pub blink_closing: Image<'static>,
    pub blink_closed: Image<'static>,
    pub blink_opening: Image<'static>,
}

pub(crate) struct TrayMenuItems {
    pub(crate) status_items: StatusMenuItems,
    pub(crate) blink_metric_items: BlinkMetricMenuItems,
    pub(crate) active_item: RuntimeMenuItem,
    pub(crate) dry_run_item: RuntimeCheckMenuItem,
    pub(crate) verbose_item: RuntimeCheckMenuItem,
    pub(crate) start_at_login_item: RuntimeCheckMenuItem,
    pub(crate) allow_display_sleep_item: RuntimeCheckMenuItem,
    pub(crate) interval_items: HashMap<u32, RuntimeCheckMenuItem>,
}
