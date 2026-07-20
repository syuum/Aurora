use aurora_core::{AuroraError, error::Result}; // AuroraError をインポートします
use reqwest::Client;
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    pub assets: Vec<GitHubAsset>,
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

pub struct Repository {
    client: Client,
    base_url: String,
}

impl Repository {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn fetch_plugin(&self, owner: &str, repo: &str, version: &str) -> Result<Vec<u8>> {
        let url = format!(
            "https://api.github.com/repos/{}/{}/releases/tags/{}",
            owner, repo, version
        );
        
        // エラーハンドリングを追加
        let response = self.client.get(&url).send().await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        let release: GitHubRelease = response.json().await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        
        if let Some(asset) = release.assets.iter().find(|a| a.name.ends_with(".aurora")) {
            // エラーハンドリングを追加
            let data = self.client.get(&asset.browser_download_url).send().await
                .map_err(|e| AuroraError::Plugin(e.to_string()))?
                .bytes().await
                .map_err(|e| AuroraError::Plugin(e.to_string()))?;
            Ok(data.to_vec())
        } else {
            Err(AuroraError::Plugin(
                "No .aurora asset found".to_string(),
            ))
        }
    }

    pub async fn list_releases(&self, owner: &str, repo: &str) -> Result<Vec<GitHubRelease>> {
        let url = format!("https://api.github.com/repos/{}/{}/releases", owner, repo);
        // エラーハンドリングを追加
        let response = self.client.get(&url).send().await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        let releases = response.json().await
            .map_err(|e| AuroraError::Plugin(e.to_string()))?;
        Ok(releases)
    }
}