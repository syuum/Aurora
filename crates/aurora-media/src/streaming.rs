use aurora_core::error::Result;
use tracing::info;

pub struct StreamingClient {
    buffer_size: usize,
    url: Option<String>,
}

impl StreamingClient {
    pub fn new(buffer_size: usize) -> Self {
        Self {
            buffer_size,
            url: None,
        }
    }

    pub async fn connect(&mut self, url: &str) -> Result<()> {
        info!("Connecting to stream: {}", url);
        self.url = Some(url.to_string());
        Ok(())
    }

    pub async fn read_chunk(&self) -> Result<Vec<u8>> {
        Ok(vec![0u8; self.buffer_size])
    }

    pub fn disconnect(&mut self) {
        info!("Disconnected from stream");
        self.url = None;
    }

    pub fn is_connected(&self) -> bool {
        self.url.is_some()
    }
}
