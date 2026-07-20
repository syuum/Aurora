pub mod device;
pub mod buffer;
pub mod texture;
pub mod shader;
pub mod pipeline;
pub mod framebuffer;
pub mod postprocessing;
pub mod batch;
pub mod profiler;
pub mod error;

pub use device::GpuDevice;
pub use buffer::{VertexBuffer, UniformBuffer};
pub use texture::Texture;
pub use shader::{Shader, ShaderCompiler};
pub use pipeline::RenderPipeline;
pub use framebuffer::Framebuffer;
pub use postprocessing::PostProcessor;
pub use batch::BatchBuilder;
pub use profiler::GpuProfiler;
pub use error::{GpuError, Result};

use aurora_core::error::Result as CoreResult;

/// GPU レンダリングエンジン
pub struct GpuRenderer {
    device: GpuDevice,
    pipeline: RenderPipeline,
    framebuffer: Framebuffer,
    post_processor: PostProcessor,
    profiler: GpuProfiler,
}

impl GpuRenderer {
    pub async fn new() -> CoreResult<Self> {
        let device = GpuDevice::new().await?;
        let pipeline = RenderPipeline::new(&device).await?;
        let framebuffer = Framebuffer::new(&device, 1920, 1080).await?;
        let post_processor = PostProcessor::new(&device)?;
        let profiler = GpuProfiler::new();

        Ok(Self {
            device,
            pipeline,
            framebuffer,
            post_processor,
            profiler,
        })
    }

    pub async fn render_frame(&mut self, commands: Vec<DrawCommand>) -> CoreResult<Vec<u8>> {
        let _scope = self.profiler.scope("render_frame");

        let batch = BatchBuilder::new(&self.device)
            .build_from_commands(commands)
            .await?;

        self.device.execute_batch(&batch).await?;
        self.post_processor.apply(&self.device).await?;

        Ok(vec![])
    }

    pub fn get_stats(&self) -> GpuStats {
        self.profiler.get_stats()
    }
}

#[derive(Debug, Clone)]
pub struct DrawCommand {
    pub geometry: Geometry,
    pub color: [f32; 4],
    pub position: [f32; 2],
    pub size: [f32; 2],
}

#[derive(Debug, Clone)]
pub enum Geometry {
    Rect,
    Circle,
    Text { content: String, font_size: u32 },
    Custom(Vec<[f32; 2]>),
}

#[derive(Debug, Clone)]
pub struct GpuStats {
    pub fps: f32,
    pub gpu_time_ms: f32,
    pub memory_used: u64,
}
