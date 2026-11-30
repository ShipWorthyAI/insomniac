use std::sync::Mutex;

use tauri::Wry;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};

use super::status::{StatusRowLabels, StatusRowVisibility};

pub(crate) struct StatusMenuItems {
    pub(crate) running_for: MenuItem<Wry>,
    pub(crate) blinking_in: MenuItem<Wry>,
    pub(crate) separator: PredefinedMenuItem<Wry>,
    visibility: Mutex<StatusRowVisibility>,
}

impl StatusMenuItems {
    pub(crate) fn new(
        running_for: MenuItem<Wry>,
        blinking_in: MenuItem<Wry>,
        separator: PredefinedMenuItem<Wry>,
    ) -> Self {
        Self {
            running_for,
            blinking_in,
            separator,
            visibility: Mutex::new(StatusRowVisibility::Hidden),
        }
    }

    pub(super) fn apply(&self, menu: &Menu<Wry>, labels: &StatusRowLabels) -> Result<(), String> {
        self.running_for
            .set_text(&labels.running_for)
            .map_err(|e| e.to_string())?;
        self.blinking_in
            .set_text(&labels.blinking_in)
            .map_err(|e| e.to_string())?;
        self.sync_visibility(menu, labels.visibility)
    }

    fn sync_visibility(&self, menu: &Menu<Wry>, target: StatusRowVisibility) -> Result<(), String> {
        let mut current = self
            .visibility
            .lock()
            .map_err(|_| "status row visibility lock poisoned".to_string())?;
        if *current == target {
            return Ok(());
        }

        self.remove_visible(menu, *current)?;
        self.insert_visible(menu, target)?;
        *current = target;
        Ok(())
    }

    fn remove_visible(
        &self,
        menu: &Menu<Wry>,
        visibility: StatusRowVisibility,
    ) -> Result<(), String> {
        match visibility {
            StatusRowVisibility::Hidden => Ok(()),
            StatusRowVisibility::RunningOnly => {
                menu.remove(&self.separator).map_err(|e| e.to_string())?;
                menu.remove(&self.running_for).map_err(|e| e.to_string())
            }
            StatusRowVisibility::Both => {
                menu.remove(&self.separator).map_err(|e| e.to_string())?;
                menu.remove(&self.blinking_in).map_err(|e| e.to_string())?;
                menu.remove(&self.running_for).map_err(|e| e.to_string())
            }
        }
    }

    fn insert_visible(
        &self,
        menu: &Menu<Wry>,
        visibility: StatusRowVisibility,
    ) -> Result<(), String> {
        match visibility {
            StatusRowVisibility::Hidden => Ok(()),
            StatusRowVisibility::RunningOnly => {
                menu.insert(&self.running_for, 0)
                    .map_err(|e| e.to_string())?;
                menu.insert(&self.separator, 1).map_err(|e| e.to_string())
            }
            StatusRowVisibility::Both => {
                menu.insert(&self.running_for, 0)
                    .map_err(|e| e.to_string())?;
                menu.insert(&self.blinking_in, 1)
                    .map_err(|e| e.to_string())?;
                menu.insert(&self.separator, 2).map_err(|e| e.to_string())
            }
        }
    }
}
