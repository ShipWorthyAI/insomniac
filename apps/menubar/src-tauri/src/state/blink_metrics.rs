use insomniac_core::metrics::Metrics;
use tauri::Wry;
use tauri::menu::MenuItem;

pub(crate) const MENU_SESSION_BLINKS: &str = "session_blinks";
pub(crate) const MENU_TOTAL_BLINKS: &str = "total_blinks";
pub(crate) const MENU_AVERAGE_BLINKS: &str = "average_blinks";

pub(crate) struct BlinkMetricMenuItems {
    pub(crate) session_blinks: MenuItem<Wry>,
    pub(crate) total_blinks: MenuItem<Wry>,
    pub(crate) average_blinks: MenuItem<Wry>,
}

impl BlinkMetricMenuItems {
    pub(super) fn set_texts(&self, labels: &BlinkMetricLabels) -> Result<(), String> {
        self.session_blinks
            .set_text(&labels.session_blinks)
            .map_err(|e| e.to_string())?;
        self.total_blinks
            .set_text(&labels.total_blinks)
            .map_err(|e| e.to_string())?;
        self.average_blinks
            .set_text(&labels.average_blinks)
            .map_err(|e| e.to_string())
    }
}

pub(super) struct BlinkMetricLabels {
    session_blinks: String,
    total_blinks: String,
    average_blinks: String,
}

impl BlinkMetricLabels {
    pub(super) fn from_counts(session_blinks: u64, metrics: &Metrics) -> Self {
        Self {
            session_blinks: format!("Session Blinks: {session_blinks}"),
            total_blinks: format!("All-time Blinks: {}", metrics.total_blinks),
            average_blinks: format!(
                "Average per session: {:.2}",
                metrics.average_blinks_per_session()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_blink_metric_rows() {
        let metrics = Metrics {
            schema_version: 1,
            total_blinks: 9,
            session_count: 4,
        };

        let labels = BlinkMetricLabels::from_counts(3, &metrics);

        assert_eq!(labels.session_blinks, "Session Blinks: 3");
        assert_eq!(labels.total_blinks, "All-time Blinks: 9");
        assert_eq!(labels.average_blinks, "Average per session: 2.25");
    }
}
