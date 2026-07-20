use crate::error::Result;
use aurora_core::event::Event;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::debug;

pub struct EventProxy {
    tx: mpsc::Sender<Event>,
    rx: mpsc::Receiver<Event>,
}

impl EventProxy {
    pub fn new(capacity: usize) -> (Self, EventProxyReceiver) {
        let (tx, rx) = mpsc::channel(capacity);
        let receiver = EventProxyReceiver {
            rx: Some(rx),
        };
        
        (Self { tx, rx: mpsc::channel(capacity).1 }, receiver)
    }

    pub async fn forward_event(&self, event: Event) -> Result<()> {
        debug!("Forwarding event: {:?}", event);
        self.tx.send(event).await?;
        Ok(())
    }
}

pub struct EventProxyReceiver {
    rx: Option<mpsc::Receiver<Event>>,
}

impl EventProxyReceiver {
    pub async fn recv(&mut self) -> Option<Event> {
        if let Some(ref mut rx) = self.rx {
            rx.recv().await
        } else {
            None
        }
    }
}
