use crate::device::GpuDevice;
use crate::error::Result;

pub struct VertexBuffer {
    buffer: Option<wgpu::Buffer>,
    size: u64,
}

impl VertexBuffer {
    pub fn new(device: &GpuDevice, data: &[u8]) -> Result<Self> {
        let buffer = if let Some(gpu_device) = device.get_device() {
            let buf = gpu_device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Vertex Buffer"),
                size: data.len() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            Some(buf)
        } else {
            None
        };

        Ok(Self {
            buffer,
            size: data.len() as u64,
        })
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}

pub struct UniformBuffer {
    buffer: Option<wgpu::Buffer>,
    size: u64,
}

impl UniformBuffer {
    pub fn new(device: &GpuDevice, data: &[u8]) -> Result<Self> {
        let buffer = if let Some(gpu_device) = device.get_device() {
            let buf = gpu_device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Uniform Buffer"),
                size: data.len() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            Some(buf)
        } else {
            None
        };

        Ok(Self {
            buffer,
            size: data.len() as u64,
        })
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}
