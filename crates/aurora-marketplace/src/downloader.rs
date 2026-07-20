use aurora_core::error::Result;
use reqwest::Client;
use sha2::{Sha256, Digest};
use std::io::Write;

pub struct Downloader {
    client: Client,
}

impl Downloader {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn download(&self, url: &str, _version: &str) -> Result<Vec<u8>> {
        let response = self.client.get(url).send().await?;
        let data = response.bytes().await?.to_vec();
        Ok(data)
    }

    pub async fn download_with_checksum(
        &self,
        url: &str,
        expected_sha256: &str,
    ) -> Result<Vec<u8>> {
        let data = self.download(url, "").await?;
        
        let mut hasher = Sha256::new();
        hasher.update(&data);
        let result = hasher.finalize();
        let checksum = format!("{:x}", result);

        if checksum != expected_sha256 {
            return Err(aurora_core::error::AuroraError::Plugin(
                format!("Checksum mismatch: expected {}, got {}", expected_sha256, checksum),
            ));
        }

        Ok(data)
    }

    pub fn calculate_checksum(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }
}
