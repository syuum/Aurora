use thiserror::Error;

#[derive(Error, Debug)]
pub enum MediaError {
    #[error("Format not supported: {0}")]
    UnsupportedFormat(String),

    #[error("Codec not available: {0}")]
    CodecNotAvailable(String),

    #[error("Playback error: {0}")]
    PlaybackError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Image error: {0}")]
    ImageError(#[from] image::ImageError),
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
