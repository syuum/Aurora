pub mod batch;
pub mod buffer;
pub mod device;
pub mod error;
pub mod framebuffer;
pub mod pipeline;
pub mod postprocessing;
pub mod profiler;
pub mod shader;
pub mod texture;

pub use batch::BatchBuilder;
pub use buffer::{UniformBuffer, VertexBuffer};
pub use device::GpuDevice;
pub use error::{GpuError, Result};
pub use framebuffer::Framebuffer;
pub use pipeline::RenderPipeline;
pub use postprocessing::PostProcessor;
pub use profiler::GpuProfiler;
pub use shader::{Shader, ShaderCompiler};
pub use texture::Texture;

// AuroraError も一緒にインポートします
use aurora_core::error::{AuroraError, Result as CoreResult};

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
        // 各呼び出しに `.map_err` を追加して AuroraError::Plugin に変換します
        let device = GpuDevice::new()
            .await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        let pipeline = RenderPipeline::new(&device)
            .await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        let framebuffer = Framebuffer::new(&device, 1920, 1080)
            .await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        let post_processor =
            PostProcessor::new(&device).map_err(|e| AuroraError::Plugin(e.to_string()))?;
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

        // 実行時のエラー処理も同様に変換します
        let batch = BatchBuilder::new(&self.device)
            .build_from_commands(commands)
            .await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;

        self.device
            .execute_batch(&batch)
            .await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        self.post_processor
            .apply(&self.device)
            .await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;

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
