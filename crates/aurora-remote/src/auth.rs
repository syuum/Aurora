use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::clone::Clone;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteHost {
    pub host: String,
    pub auth_method: AuthMethod,
    pub known_hosts_check: bool,
    pub tunnel_compression: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthMethod {
    PublicKey { key_path: PathBuf },
    Password { password: String },
    AgentForwarding,
}

impl RemoteHost {
    pub fn from_ssh_config(config: &str) -> Result<Self, Box<dyn std::error::Error>> {
        // Parse SSH config format: "user@host:port"
        let parts: Vec<&str> = config.split('@').collect();
        if parts.len() != 2 {
            return Err("Invalid SSH config format".into());
        }

        let host_port = parts[1];
        let host = if host_port.contains(':') {
            host_port.split(':').next().unwrap().to_string()
        } else {
            host_port.to_string()
        };

        Ok(Self {
            host,
            auth_method: AuthMethod::PublicKey {
                key_path: PathBuf::from("~/.ssh/id_rsa"),
            },
            known_hosts_check: true,
            tunnel_compression: true,
        })
    }

    pub fn with_auth(mut self, auth: AuthMethod) -> Self {
        self.auth_method = auth;
        self
    }
}
