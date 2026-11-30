use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use insomniac_core::config::{self, Config};
use insomniac_core::engine::{Engine, EngineConfig, EngineHandle};
use insomniac_core::idle::SystemIdle;
use insomniac_core::metrics::{self, Metrics};
use insomniac_core::mouse::SystemMouse;
use insomniac_core::runtime_status;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::TrayIcon;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

mod blink;
mod blink_metrics;
mod countdown_ticker;
mod engine_events;
mod engine_generation;
pub(super) mod engine_lifecycle;
mod keep_awake;
pub(crate) mod power_events;
mod session_metrics;
mod session_toggle;
mod status;
pub(crate) mod status_menu;
#[cfg(test)]
mod tests;
mod tray_items;

use blink::BlinkAnimation;
use blink_metrics::BlinkMetricLabels;
use countdown_ticker::CountdownTicker;
use engine_events::TrayEventSink;
use engine_generation::EngineGenerationTracker;
use status::StatusDisplay;
pub use tray_items::TrayIcons;

pub(crate) use blink_metrics::{
    BlinkMetricMenuItems, MENU_AVERAGE_BLINKS, MENU_SESSION_BLINKS, MENU_TOTAL_BLINKS,
};
pub(crate) use tray_items::TrayMenuItems;

use crate::config_store;

#[derive(Clone)]
pub(super) enum WorkerEngineExit {
    Error(String),
    Stopped,
}

pub const MENU_RUNNING_FOR: &str = "running_for";
pub const MENU_BLINKING_IN: &str = "blinking_in";
pub const MENU_SESSION_HEADER: &str = "session_header";
pub const MENU_SETTINGS_HEADER: &str = "settings_header";
pub const MENU_ACTIVE: &str = "active";
pub const MENU_DRY_RUN: &str = "dry_run";
pub const MENU_VERBOSE: &str = "verbose";
pub const MENU_START_AT_LOGIN: &str = "start_at_login";
pub const MENU_ALLOW_DISPLAY_SLEEP: &str = "allow_display_sleep";
pub const MENU_INTERVAL_1: &str = "interval_1";
pub const MENU_INTERVAL_3: &str = "interval_3";
pub const MENU_INTERVAL_5: &str = "interval_5";
pub const MENU_INTERVAL_10: &str = "interval_10";
pub const MENU_INTERVAL_15: &str = "interval_15";

pub struct AppState {
    pub config: Mutex<Config>,
    pub engine: Mutex<Option<EngineHandle>>,
    pub tray: TrayIcon<Wry>,
    tray_menu: Menu<Wry>,
    active_item: MenuItem<Wry>,
    pub dry_run_item: CheckMenuItem<Wry>,
    pub verbose_item: CheckMenuItem<Wry>,
    pub start_at_login_item: CheckMenuItem<Wry>,
    pub allow_display_sleep_item: CheckMenuItem<Wry>,
    pub interval_items: HashMap<u32, CheckMenuItem<Wry>>,
    pub icons: TrayIcons,
    status_items: status_menu::StatusMenuItems,
    blink_metric_items: BlinkMetricMenuItems,
    status_display: Arc<StatusDisplay>,
    metrics: Arc<Mutex<Metrics>>,
    blink_animation: Mutex<BlinkAnimation>,
    engine_generation: Mutex<EngineGenerationTracker>,
    countdown_ticker: Mutex<CountdownTicker>,
    keep_awake: Mutex<keep_awake::SystemIdleKeepAwake>,
}

impl AppState {
    pub(crate) fn new(
        tray: TrayIcon<Wry>,
        tray_menu: Menu<Wry>,
        menu_items: TrayMenuItems,
        icons: TrayIcons,
    ) -> Self {
        let status_display = Arc::new(StatusDisplay::new());
        let metrics = Arc::new(Mutex::new(metrics::load()));
        Self {
            config: Mutex::new(config::defaults()),
            engine: Mutex::new(None),
            tray,
            tray_menu,
            active_item: menu_items.active_item,
            dry_run_item: menu_items.dry_run_item,
            verbose_item: menu_items.verbose_item,
            start_at_login_item: menu_items.start_at_login_item,
            allow_display_sleep_item: menu_items.allow_display_sleep_item,
            interval_items: menu_items.interval_items,
            icons,
            status_items: menu_items.status_items,
            blink_metric_items: menu_items.blink_metric_items,
            status_display,
            metrics,
            blink_animation: Mutex::new(BlinkAnimation::new()),
            engine_generation: Mutex::new(EngineGenerationTracker::new()),
            countdown_ticker: Mutex::new(CountdownTicker::new()),
            keep_awake: Mutex::new(keep_awake::system()),
        }
    }

    pub fn request_apply_ui_state(app: &AppHandle) -> Result<(), String> {
        let app_for_ui = app.clone();
        app.run_on_main_thread(move || {
            let state = app_for_ui.state::<AppState>();
            if let Err(err) = state.apply_ui_state(&app_for_ui) {
                log::error!("failed to apply menubar UI state: {err}");
            }
        })
        .map_err(|e| e.to_string())
    }

    pub(crate) fn apply_ui_state(&self, app: &AppHandle) -> Result<(), String> {
        let cfg = self
            .config
            .lock()
            .map_err(|_| "config lock poisoned".to_string())?;
        let active = self
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?
            .as_ref()
            .is_some_and(|handle| handle.is_running());
        self.dry_run_item
            .set_checked(cfg.dry_run)
            .map_err(|e| e.to_string())?;
        self.verbose_item
            .set_checked(cfg.verbose)
            .map_err(|e| e.to_string())?;
        self.allow_display_sleep_item
            .set_checked(cfg.allow_display_sleep)
            .map_err(|e| e.to_string())?;
        self.active_item
            .set_text(session_toggle::session_toggle_label(active))
            .map_err(|e| e.to_string())?;
        for (minutes, item) in &self.interval_items {
            item.set_checked(*minutes == cfg.interval_minutes)
                .map_err(|e| e.to_string())?;
        }
        drop(cfg);
        self.start_at_login_item
            .set_checked(app.autolaunch().is_enabled().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let metrics = self
            .metrics
            .lock()
            .map_err(|_| "metrics lock poisoned".to_string())?
            .clone();
        let labels = BlinkMetricLabels::from_counts(self.status_display.session_blinks(), &metrics);
        let status_labels = self.status_display.row_labels();
        self.status_items.apply(&self.tray_menu, &status_labels)?;
        self.blink_metric_items.set_texts(&labels)?;
        self.update_tray_icon(active)
    }

    pub fn update_config<F>(&self, app: &AppHandle, update: F) -> Result<(), String>
    where
        F: FnOnce(&mut Config),
    {
        {
            let mut cfg = self
                .config
                .lock()
                .map_err(|_| "config lock poisoned".to_string())?;
            update(&mut cfg);
            config::validate(&cfg).map_err(|e| e.name())?;
            config_store::save(cfg.clone()).map_err(|e| e.name())?;
        }
        self.restart_engine_if_running(app)?;
        Self::request_apply_ui_state(app)
    }

    pub fn set_active(&self, app: &AppHandle, enabled: bool) -> Result<(), String> {
        if enabled {
            self.start_engine_with_session_start(app, None)
        } else {
            self.stop_engine();
            Self::request_apply_ui_state(app)
        }
    }

    fn start_engine_with_session_start(
        &self,
        app: &AppHandle,
        session_started_at: Option<Instant>,
    ) -> Result<(), String> {
        if self
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?
            .as_ref()
            .is_some_and(|handle| handle.is_running())
        {
            return Ok(());
        }

        let cfg = self
            .config
            .lock()
            .map_err(|_| "config lock poisoned".to_string())?
            .clone();
        let engine_cfg = EngineConfig::from_config(&cfg).map_err(|e| e.name())?;
        keep_awake::start_for_config(&self.keep_awake, &cfg)?;
        let interval = Duration::from_nanos(engine_cfg.interval_ns);
        session_metrics::record_session_start(session_started_at, &self.metrics)
            .map_err(str::to_string)?;
        self.status_display
            .set_running_with_session_start(interval, session_started_at);

        let next_blink_at_ms = runtime_status::now_ms().saturating_add(interval.as_millis() as u64);
        let _ = runtime_status::write_status(&runtime_status::status_from_config(
            &cfg,
            next_blink_at_ms,
        ));
        let generation = self.next_engine_generation()?;

        let sink = TrayEventSink {
            app: app.clone(),
            status_display: Arc::clone(&self.status_display),
            metrics: Arc::clone(&self.metrics),
            cfg,
            interval,
            generation,
        };
        let handle = Engine::spawn(
            engine_cfg,
            SystemMouse::new(),
            SystemIdle::new(),
            seed_from_time(),
            sink,
        );
        *self
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())? = Some(handle);

        self.countdown_ticker
            .lock()
            .map_err(|_| "countdown_ticker lock poisoned".to_string())?
            .start(app.clone());

        Self::request_apply_ui_state(app)
    }
}

fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0)
}
