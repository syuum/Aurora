use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ConflictStrategy {
    LocalWins,
    RemoteWins,
    ManualResolve,
    Merge,
}

pub struct ConflictResolver {
    strategy: ConflictStrategy,
}

impl ConflictResolver {
    pub fn new(strategy: ConflictStrategy) -> Self {
        Self { strategy }
    }

    pub fn resolve(&self, local: &str, remote: &str) -> String {
        match self.strategy {
            ConflictStrategy::LocalWins => local.to_string(),
            ConflictStrategy::RemoteWins => remote.to_string(),
            ConflictStrategy::ManualResolve => {
                // Mark for manual review
                format!("<<<<<<< LOCAL\n{}\n=======\n{}\n>>>>>>> REMOTE", local, remote)
            }
            ConflictStrategy::Merge => {
                // Simple merge: combine both
                format!("{}\n{}", local, remote)
            }
        }
    }
}
