use aurora_core::error::Result;
use tracing::info;

pub struct AudioEngine {
    volume: f32,
    is_muted: bool,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            volume: 1.0,
            is_muted: false,
        }
    }

    pub async fn play(&self, audio_path: &str) -> Result<()> {
        info!("Playing audio: {}", audio_path);
        Ok(())
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        info!("Volume set to {:.2}", self.volume);
    }

    pub fn get_volume(&self) -> f32 {
        self.volume
    }

    pub fn mute(&mut self) {
        self.is_muted = true;
        info!("Audio muted");
    }

    pub fn unmute(&mut self) {
        self.is_muted = false;
        info!("Audio unmuted");
    }

    pub fn is_muted(&self) -> bool {
        self.is_muted
    }
}
