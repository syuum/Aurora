use crate::device::GpuDevice;
use crate::error::Result;

pub struct Texture {
    texture: Option<wgpu::Texture>,
    view: Option<wgpu::TextureView>,
    width: u32,
    height: u32,
}

impl Texture {
    pub fn new(device: &GpuDevice, width: u32, height: u32, data: &[u8]) -> Result<Self> {
        let (texture, view) = if let Some(gpu_device) = device.get_device() {
            let tex = gpu_device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Texture"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let v = tex.create_view(&Default::default());
            (Some(tex), Some(v))
        } else {
            (None, None)
        };

        Ok(Self {
            texture,
            view,
            width,
            height,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn get_view(&self) -> Option<&wgpu::TextureView> {
        self.view.as_ref()
    }
}
