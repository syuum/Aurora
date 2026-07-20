use flate2::Compression;
use flate2::write::GzEncoder;
use flate2::read::GzDecoder;
use std::io::{Write, Read};

pub struct Compressor;

impl Compressor {
    pub fn compress(data: &[u8]) -> std::io::Result<Vec<u8>> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data)?;
        encoder.finish()
    }

    pub fn decompress(data: &[u8]) -> std::io::Result<Vec<u8>> {
        let mut decoder = GzDecoder::new(data);
        let mut result = Vec::new();
        decoder.read_to_end(&mut result)?;
        Ok(result)
    }

    pub fn compression_ratio(original: &[u8], compressed: &[u8]) -> f32 {
        if original.is_empty() {
            return 0.0;
        }
        compressed.len() as f32 / original.len() as f32
    }
}
