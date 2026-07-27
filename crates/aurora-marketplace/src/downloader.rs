use aurora_core::{error::Result, AuroraError};
use reqwest::Client;
use tracing::info;

pub struct Downloader {
    client: Client,
}

impl Downloader {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    /// Downloads a plugin package from its resolved `download_url`.
    /// `version` is used for logging/diagnostics only, since `download_url`
    /// already points at the specific release asset.
    pub async fn download(&self, url: &str, version: &str) -> Result<Vec<u8>> {
        info!("Downloading plugin version {} from {}", version, url);

        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| AuroraError::Plugin(format!("download request failed: {e}")))?;

        if !response.status().is_success() {
            return Err(AuroraError::Plugin(format!(
                "download failed with status {}: {}",
                response.status(),
                url
            )));
        }

        let bytes = response
            .bytes()
            .await
            .map_err(|e| AuroraError::Plugin(format!("failed to read download body: {e}")))?;

        Ok(bytes.to_vec())
    }
}

impl Default for Downloader {
    fn default() -> Self {
        Self::new()
    }
}