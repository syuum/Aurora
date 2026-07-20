use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum GitStatus {
    Committed,
    Modified,
    Untracked,
    Ignored,
}

impl Default for GitStatus {
    fn default() -> Self {
        Self::Untracked
    }
}

impl GitStatus {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Committed => "✓",
            Self::Modified => "~",
            Self::Untracked => "✗",
            Self::Ignored => "⊘",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Committed => "Committed",
            Self::Modified => "Modified",
            Self::Untracked => "Untracked",
            Self::Ignored => "Ignored",
        }
    }
}
