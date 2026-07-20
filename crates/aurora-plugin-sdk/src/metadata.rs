use semver::Version;
use serde::{Deserialize, Serialize};

use crate::capability::Capability;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDependency {
    pub id: String,
    pub version_req: String, // semver::VersionReq文字列("^1.0"等)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetadata {
    pub id: String, // "com.aurora.spotify" 形式
    pub name: String,
    pub version: Version,
    pub authors: Vec<String>,
    pub dependencies: Vec<PluginDependency>,
    pub capabilities: Vec<Capability>,
    /// 署名データ(Marketplace配布時に付与、Rust cdylibのローカル開発時はNone許容)
    pub signature: Option<String>,
}