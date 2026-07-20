use crate::device::GpuDevice;
use crate::error::Result;

#[derive(Debug, Clone, Copy)]
pub enum PostEffect {
    FXAA,       // Fast Approximate Anti-Aliasing
    Bloom,      // Bloom effect
    ColorGrade, // Color grading
    Vignette,   // Vignette effect
}

pub struct PostProcessor {
    effects: Vec<PostEffect>,
}

impl PostProcessor {
    pub fn new(_device: &GpuDevice) -> Result<Self> {
        Ok(Self {
            effects: vec![PostEffect::FXAA],
        })
    }

    pub fn add_effect(&mut self, effect: PostEffect) {
        self.effects.push(effect);
    }

    pub fn remove_effect(&mut self, effect: PostEffect) {
        self.effects.retain(|e| !matches!(e, effect));
    }

    pub async fn apply(&self, _device: &GpuDevice) -> Result<()> {
        for effect in &self.effects {
            match effect {
                PostEffect::FXAA => tracing::debug!("Applying FXAA"),
                PostEffect::Bloom => tracing::debug!("Applying Bloom"),
                PostEffect::ColorGrade => tracing::debug!("Applying Color Grading"),
                PostEffect::Vignette => tracing::debug!("Applying Vignette"),
            }
        }
        Ok(())
    }
}
