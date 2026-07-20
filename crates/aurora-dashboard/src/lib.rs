pub mod dashboard;
pub mod widgets;
pub mod layout;
pub mod stats;

pub use dashboard::DashboardWindow;
pub use layout::GridLayout;
pub use stats::SystemStats;

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum LayoutMode {
    Grid,
    Compact,
    Full,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardConfig {
    pub refresh_interval: Duration,
    pub layout_mode: LayoutMode,
    pub show_gpu: bool,
    pub show_battery: bool,
    pub show_docker: bool,
    pub show_git: bool,
}

impl Default for DashboardConfig {
    fn default() -> Self {
        Self {
            refresh_interval: Duration::from_secs(2),
            layout_mode: LayoutMode::Grid,
            show_gpu: true,
            show_battery: true,
            show_docker: true,
            show_git: true,
        }
    }
}
