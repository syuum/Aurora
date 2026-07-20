use crate::error::Result;
use aurora_core::error::AuroraError;
use tracing::info;

pub struct GpuDevice {
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    available: bool,
}

impl GpuDevice {
    pub async fn new() -> Result<Self> {
        info!("Initializing GPU device");

        // インスタンス記述子のフィールドをすべて指定します
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            flags: wgpu::InstanceFlags::default(),
            backend_options: wgpu::BackendOptions::default(),
            memory_budget_thresholds: Default::default(),
            display: Default::default(),
        });

        // 戻り値が Result型 になっているため、Ok/Err でマッチングします
        match pollster::block_on(async {
            instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
        }) {
            Ok(adapter) => {
                match pollster::block_on(
                    adapter.request_device(&Default::default()),
                ) {
                    Ok((device, queue)) => {
                        info!("GPU device initialized successfully");
                        Ok(Self {
                            device: Some(device),
                            queue: Some(queue),
                            available: true,
                        })
                    }
                    Err(e) => {
                        tracing::warn!("Failed to create device: {}", e);
                        Ok(Self {
                            device: None,
                            queue: None,
                            available: false,
                        })
                    }
                }
            }
            Err(e) => {
                tracing::warn!("No GPU adapter found, falling back to CPU: {}", e);
                Ok(Self {
                    device: None,
                    queue: None,
                    available: false,
                })
            }
        }
    }

    pub fn is_available(&self) -> bool {
        self.available && self.device.is_some()
    }

    pub fn get_device(&self) -> Option<&wgpu::Device> {
        self.device.as_ref()
    }

    pub fn get_queue(&self) -> Option<&wgpu::Queue> {
        self.queue.as_ref()
    }

    pub async fn execute_batch(&self, _batch: &crate::batch::Batch) -> Result<()> {
        if !self.is_available() {
            return Err(Box::new(AuroraError::Plugin(
                "GPU device not available".to_string(),
            )));
        }
        Ok(())
    }
}

impl Clone for GpuDevice {
    fn clone(&self) -> Self {
        Self {
            device: None,
            queue: None,
            available: self.available,
        }
    }
}