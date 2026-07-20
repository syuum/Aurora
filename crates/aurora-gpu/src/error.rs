use thiserror::Error;

#[derive(Error, Debug)]
pub enum GpuError {
    #[error("GPU device not available")]
    DeviceNotAvailable,

    #[error("Shader compilation error: {0}")]
    ShaderCompilationError(String),

    #[error("Buffer error: {0}")]
    BufferError(String),

    #[error("Rendering error: {0}")]
    RenderingError(String),
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
