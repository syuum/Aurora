use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;
use aurora_core::error::Result;
use crate::metadata::PluginMetadata;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishRequest {
    pub metadata: PluginMetadata,
    pub plugin_path: String,
    pub publisher_email: String,
    pub api_token: String,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResponse {
    pub success: bool,
    pub plugin_id: String,
    pub version: String,
    pub url: String,
}

pub async fn publish(request: PublishRequest) -> Result<PublishResponse> {
    // Verify plugin exists
    if !Path::new(&request.plugin_path).exists() {
        return Err(aurora_core::error::AuroraError::Plugin(
            "Plugin file not found".to_string(),
        ));
    }

    // Verify metadata
    let warnings = request.metadata.verify_capabilities();
    for warning in warnings {
        tracing::warn!("Publish warning: {}", warning);
    }

    // Dry run or actual publish
    if request.dry_run {
        tracing::info!("Dry run: would publish {} v{}", request.metadata.id, request.metadata.version);
    } else {
        // In a real implementation, this would upload to the marketplace server
        tracing::info!("Publishing {} v{}", request.metadata.id, request.metadata.version);
    }

    Ok(PublishResponse {
        success: true,
        plugin_id: request.metadata.id.clone(),
        version: request.metadata.version,
        url: format!("https://marketplace.aurora-tde.org/plugins/{}", request.metadata.id.clone()),
    })
}
