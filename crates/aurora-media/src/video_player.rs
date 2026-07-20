use aurora_core::error::Result;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub path: String,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub codec: String,
}

pub struct VideoPlayer {
    current_video: Option<VideoInfo>,
    current_time: f64,
    is_playing: bool,
}

impl VideoPlayer {
    pub fn new() -> Self {
        Self {
            current_video: None,
            current_time: 0.0,
            is_playing: false,
        }
    }

    pub async fn load(&mut self, path: &str) -> Result<VideoInfo> {
        info!("Loading video: {}", path);

        let info = VideoInfo {
            path: path.to_string(),
            duration: 120.0,
            width: 1920,
            height: 1080,
            fps: 30.0,
            codec: "h264".to_string(),
        };

        self.current_video = Some(info.clone());
        Ok(info)
    }

    pub fn play(&mut self) {
        info!("Playing video");
        self.is_playing = true;
    }

    pub fn pause(&mut self) {
        info!("Pausing video");
        self.is_playing = false;
    }

    pub fn seek(&mut self, time: f64) -> Result<()> {
        info!("Seeking to {:.2}s", time);
        self.current_time = time;
        Ok(())
    }

    pub fn get_current_time(&self) -> f64 {
        self.current_time
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing
    }
}
