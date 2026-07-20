use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub window_type: String,
    pub created_at: DateTime<Utc>,
    pub remote_host: String,
}

impl Session {
    pub fn new(window_type: String, remote_host: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            window_type,
            created_at: Utc::now(),
            remote_host,
        }
    }

    pub fn duration(&self) -> chrono::Duration {
        Utc::now() - self.created_at
    }

    pub fn is_alive(&self, timeout_secs: i64) -> bool {
        self.duration().num_seconds() < timeout_secs
    }
}
