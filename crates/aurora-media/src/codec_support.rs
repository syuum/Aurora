use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SupportedFormat {
    // Image formats
    PNG,
    JPEG,
    WEBP,
    GIF,
    TIFF,
    BMP,

    // Video formats
    MP4,
    WEBM,
    MKV,
    AVI,
    MOV,

    // Audio formats
    MP3,
    AAC,
    OGG,
    WAV,
    FLAC,
}

pub struct CodecSupport;

impl CodecSupport {
    pub fn is_format_supported(format: SupportedFormat) -> bool {
        // In production, would check runtime codec availability
        !matches!(format, SupportedFormat::MKV) // Example: MKV might not be supported everywhere
    }

    pub fn get_supported_image_formats() -> Vec<SupportedFormat> {
        vec![
            SupportedFormat::PNG,
            SupportedFormat::JPEG,
            SupportedFormat::WEBP,
            SupportedFormat::GIF,
            SupportedFormat::TIFF,
            SupportedFormat::BMP,
        ]
    }

    pub fn get_supported_video_formats() -> Vec<SupportedFormat> {
        vec![
            SupportedFormat::MP4,
            SupportedFormat::WEBM,
            SupportedFormat::MKV,
            SupportedFormat::AVI,
            SupportedFormat::MOV,
        ]
    }

    pub fn get_supported_audio_formats() -> Vec<SupportedFormat> {
        vec![
            SupportedFormat::MP3,
            SupportedFormat::AAC,
            SupportedFormat::OGG,
            SupportedFormat::WAV,
            SupportedFormat::FLAC,
        ]
    }
}
