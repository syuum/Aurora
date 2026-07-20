use std::time::Duration;
use tracing::info;

pub struct SyncScheduler {
    is_running: bool,
}

impl SyncScheduler {
    pub fn new() -> Self {
        Self {
            is_running: false,
        }
    }

    pub async fn schedule_recurring(&mut self, interval_secs: u64) {
        self.is_running = true;
        let interval = Duration::from_secs(interval_secs);
        
        tokio::spawn(async move {
            loop {
                info!("Executing scheduled sync");
                tokio::time::sleep(interval).await;
            }
        });
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }
}
