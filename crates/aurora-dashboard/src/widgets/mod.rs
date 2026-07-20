pub mod cpu;
pub mod memory;
pub mod disk;
pub mod battery;
pub mod docker;
pub mod git;
pub mod media;

pub use cpu::CpuWidget;
pub use memory::MemoryWidget;
pub use disk::DiskWidget;
pub use battery::BatteryWidget;
pub use docker::DockerWidget;
pub use git::GitWidget;
pub use media::MediaWidget;

use aurora_core::{
    draw::DrawCommand,
    window::Rect,
    error::Result,
};

#[async_trait::async_trait]
pub trait Widget {
    fn title(&self) -> &str;
    fn render(&self, area: Rect) -> Vec<DrawCommand>;
    async fn update(&mut self) -> Result<()>;
}