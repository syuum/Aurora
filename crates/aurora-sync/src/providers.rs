use aurora_core::error::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CloudProvider {
    GitHub,
    GitLab,
    GoogleDrive,
    OneDrive,
    AuroraCloud,
}

pub trait SyncProvider: Send + Sync {
    fn name(&self) -> &str;
    fn is_authenticated(&self) -> bool;
    fn authenticate(&mut self, token: &str) -> Result<()>;
}

pub struct GitHubProvider {
    authenticated: bool,
    token: Option<String>,
}

impl GitHubProvider {
    pub fn new() -> Self {
        Self {
            authenticated: false,
            token: None,
        }
    }
}

impl SyncProvider for GitHubProvider {
    fn name(&self) -> &str {
        "GitHub Gist"
    }

    fn is_authenticated(&self) -> bool {
        self.authenticated && self.token.is_some()
    }

    fn authenticate(&mut self, token: &str) -> Result<()> {
        self.token = Some(token.to_string());
        self.authenticated = true;
        Ok(())
    }
}
