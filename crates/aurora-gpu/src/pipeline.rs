use crate::device::GpuDevice;
use crate::error::Result;
use crate::shader::Shader;

pub struct RenderPipeline {
    pipeline: Option<wgpu::RenderPipeline>,
}

impl RenderPipeline {
    pub async fn new(device: &GpuDevice) -> Result<Self> {
        tracing::info!("Creating render pipeline");

        if !device.is_available() {
            return Ok(Self { pipeline: None });
        }

        Ok(Self { pipeline: None })
    }

    pub fn from_shaders(device: &GpuDevice, _vertex: &Shader, _fragment: &Shader) -> Result<Self> {
        Ok(Self { pipeline: None })
    }

    pub fn is_available(&self) -> bool {
        self.pipeline.is_some()
    }
}
