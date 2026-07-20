use super::Widget;
use crate::stats::BatteryStats;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};

pub struct BatteryWidget {
    stats: Option<BatteryStats>,
}

impl BatteryWidget {
    pub fn new() -> Self {
        Self { stats: None }
    }
}

#[async_trait::async_trait] 
impl Widget for BatteryWidget {
    fn title(&self) -> &str {
        "Battery"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();

        match &self.stats {
            Some(stats) => {
                let bar_width = ((stats.percent / 100.0) * (area.w as f32 - 6.0)) as u16;
                let bar = "█".repeat(bar_width as usize);
                let empty = " ".repeat((area.w as u16 - 6 - bar_width) as usize);

                let line = format!(" 🔋 [{}{}] {:.0}%", bar, empty, stats.percent);
                commands.push(DrawCommand::Text {
                    x: 1,
                    y: 1,
                    content: line,
                    style: Style {
                        fg: if stats.percent > 50.0 {
                            Some((0x00, 0xff, 0x00))
                        } else if stats.percent > 20.0 {
                            Some((0xff, 0xff, 0x00))
                        } else {
                            Some((0xff, 0x00, 0x00))
                        },
                        ..Default::default()
                    },
                });
            }
            None => {
                commands.push(DrawCommand::Text {
                    x: 1,
                    y: 1,
                    content: " 🔋 No battery".to_string(),
                    style: Style {
                        fg: Some((0x88, 0x88, 0x88)),
                        ..Default::default()
                    },
                });
            }
        }

        commands
    }

     async fn update(&mut self) -> Result<()> {
        match battery::Manager::new() {
            Ok(manager) => {
                if let Ok(mut batteries) = manager.batteries() {
                    // パターンを `Some(Ok(battery))` に修正
                    if let Some(Ok(battery)) = batteries.next() { 
                        self.stats = Some(BatteryStats {
                            percent: battery.energy_full_design().get::<battery::units::energy::watt_hour>() as f32,
                            time_to_empty: None,
                            time_to_full: None,
                            health: 100.0,
                        });
                    }
                }
            }
            Err(_) => {}
        }
        Ok(())
    }
}
