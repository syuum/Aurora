pub mod config_sync;
pub mod theme_sync;
pub mod workspace_sync;
pub mod conflict;
pub mod diff;
pub mod storage;
pub mod schedule;
pub mod providers;

pub use config_sync::ConfigSync;
pub use theme_sync::ThemeSync;
pub use workspace_sync::WorkspaceSync;
pub use conflict::{ConflictResolver, ConflictStrategy};
pub use diff::DiffEngine;
pub use storage::SyncStorage;
pub use schedule::SyncScheduler;
pub use providers::{SyncProvider, CloudProvider};

use aurora_core::error::Result;
use std::path::PathBuf;

/// 統一同期マネージャー
pub struct SyncManager {
    config_sync: ConfigSync,
    theme_sync: ThemeSync,
    workspace_sync: WorkspaceSync,
    storage: SyncStorage,
    scheduler: SyncScheduler,
}

impl SyncManager {
    pub async fn new(data_dir: PathBuf) -> Result<Self> {
        Ok(Self {
            config_sync: ConfigSync::new(&data_dir)?,
            theme_sync: ThemeSync::new(&data_dir)?,
            workspace_sync: WorkspaceSync::new(&data_dir)?,
            storage: SyncStorage::new(&data_dir)?,
            scheduler: SyncScheduler::new(),
        })
    }

    pub async fn sync_all(&mut self) -> Result<()> {
        tracing::info!("Starting full sync");
        
        self.config_sync.sync().await?;
        self.theme_sync.sync().await?;
        self.workspace_sync.sync().await?;
        
        self.storage.save_sync_state().await?;
        Ok(())
    }

    pub async fn enable_auto_sync(&mut self, interval_secs: u64) {
        self.scheduler.schedule_recurring(interval_secs).await;
    }
}
