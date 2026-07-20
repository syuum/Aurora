use aurora_core::error::Result;
use image::{ImageBuffer, Rgba};
use std::path::Path;
use tracing::info;

pub struct ImageProcessor;

impl ImageProcessor {
    pub fn load_image(path: &Path) -> Result<ImageData> {
        info!("Loading image: {:?}", path);

        let img = image::open(path)?;
        let rgba = img.to_rgba8();

        Ok(ImageData {
            data: rgba.into_raw(),
            width: img.width(),
            height: img.height(),
        })
    }

    pub fn resize_image(data: &ImageData, width: u32, height: u32) -> Result<ImageData> {
        info!("Resizing image to {}x{}", width, height);

        let img = ImageBuffer::<Rgba<u8>, _>::from_raw(data.width, data.height, data.data.clone())
            .ok_or(aurora_core::error::AuroraError::Plugin(
                "Failed to create image buffer".to_string(),
            ))?;

        let resized = image::imageops::resize(&img, width, height, image::imageops::FilterType::Lanczos3);

        Ok(ImageData {
            data: resized.into_raw(),
            width: resized.width(),
            height: resized.height(),
        })
    }

    pub fn rotate_image(data: &ImageData, degrees: u32) -> Result<ImageData> {
        info!("Rotating image by {} degrees", degrees);

        let img = ImageBuffer::<Rgba<u8>, _>::from_raw(data.width, data.height, data.data.clone())
            .ok_or(aurora_core::error::AuroraError::Plugin(
                "Failed to create image buffer".to_string(),
            ))?;

        let rotated = match degrees {
            90 => image::imageops::rotate90(&img),
            180 => image::imageops::rotate180(&img),
            270 => image::imageops::rotate270(&img),
            _ => img.clone(),
        };

        Ok(ImageData {
            data: rotated.into_raw(),
            width: rotated.width(),
            height: rotated.height(),
        })
    }

    pub fn crop_image(data: &ImageData, x: u32, y: u32, width: u32, height: u32) -> Result<ImageData> {
        info!("Cropping image: {}x{} at ({}, {})", width, height, x, y);

        let img = ImageBuffer::<Rgba<u8>, _>::from_raw(data.width, data.height, data.data.clone())
            .ok_or(aurora_core::error::AuroraError::Plugin(
                "Failed to create image buffer".to_string(),
            ))?;

        let cropped = image::imageops::crop_imm(&img, x, y, width, height).to_image();

        Ok(ImageData {
            data: cropped.into_raw(),
            width: cropped.width(),
            height: cropped.height(),
        })
    }
}

pub struct ImageData {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}
