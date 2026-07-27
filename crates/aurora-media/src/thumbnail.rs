use aurora_core::error::{AuroraError, Result};
use image::imageops::FilterType;
use std::io::Cursor;
use std::path::Path;
use tracing::info;

pub struct ThumbnailGenerator;

impl ThumbnailGenerator {
    /// Generates a PNG-encoded thumbnail for an image file, scaled to fit
    /// within a `size` x `size` box while preserving aspect ratio.
    pub fn generate_image_thumbnail(image_path: &Path, size: u32) -> Result<Vec<u8>> {
        info!("Generating thumbnail for image: {:?}", image_path);

        let img = image::open(image_path)
            .map_err(|e| AuroraError::Plugin(format!("failed to open image: {e}")))?;

        let thumbnail = img.resize(size, size, FilterType::Lanczos3);

        let mut buffer = Cursor::new(Vec::new());
        thumbnail
            .write_to(&mut buffer, image::ImageFormat::Png)
            .map_err(|e| AuroraError::Plugin(format!("failed to encode thumbnail: {e}")))?;

        Ok(buffer.into_inner())
    }

    /// Generates a thumbnail for a video file by extracting a frame at `time`
    /// seconds. Video frame extraction is not implemented yet; wire this up to
    /// a subprocess call to the `ffmpeg` CLI (e.g. `ffmpeg -ss {time} -i
    /// {video_path} -frames:v 1 -f image2pipe -`) or a pure-Rust demuxer
    /// instead of `ffmpeg-sys-next`, which requires system FFmpeg dev
    /// libraries to be present at build time and conflicts with this crate's
    /// `image` version when pulled in alongside `thumbnailer`.
    pub fn generate_video_thumbnail(video_path: &Path, time: f64, size: u32) -> Result<Vec<u8>> {
        info!(
            "Generating thumbnail for video: {:?} at {:.2}s (size {})",
            video_path, time, size
        );
        Ok(vec![])
    }

    pub fn cache_thumbnail(path: &Path, thumbnail_data: &[u8]) -> Result<()> {
        info!(
            "Caching thumbnail: {:?} ({} bytes)",
            path,
            thumbnail_data.len()
        );
        std::fs::write(path, thumbnail_data)
            .map_err(|e| AuroraError::Plugin(format!("failed to write thumbnail cache: {e}")))?;
        Ok(())
    }
}