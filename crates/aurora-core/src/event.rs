use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::error::WindowId;

/// システム全体で流れるイベント。型を固定しつつ、Plugin独自イベントは
/// `Custom` にJSON payloadとして格納することで拡張性を確保する。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    Input(InputEvent),
    WindowOpened(WindowId),
    WindowClosed(WindowId),
    WindowFocused(WindowId),
    WindowMoved {
        id: WindowId,
        x: i32,
        y: i32,
    },
    WindowResized {
        id: WindowId,
        w: u32,
        h: u32,
    },
    ThemeChanged(String), // theme name
    Notification(NotificationPayload),
    Custom {
        source: String,
        topic: String,
        payload: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputEvent {
    Key { code: String, modifiers: u8 },
    MouseMove { x: i32, y: i32 },
    MouseClick { x: i32, y: i32, button: u8 },
    Scroll { dx: i32, dy: i32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPayload {
    pub title: String,
    pub body: String,
    pub source_plugin: Option<String>,
}

/// EventBus: broadcastチャンネルのラッパー。
/// - `publish` は誰でも呼べる(ただしCapability層で発行元を検査する想定)
/// - `subscribe` は新しいReceiverを払い出す
#[derive(Clone)]
pub struct EventBus {
    sender: Arc<broadcast::Sender<Event>>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self {
            sender: Arc::new(sender),
        }
    }

    pub fn publish(&self, event: Event) {
        // Receiverが0でもエラーにしない(誰も聞いていないだけ)
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.sender.subscribe()
    }
}

// Anyトレイトを使った型消去版(将来、非serde型のイベントも流したい場合の拡張点)
pub trait AnyEvent: Any + Send + Sync {}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn publish_and_subscribe() {
        let bus = EventBus::new(16);
        let mut rx = bus.subscribe();

        bus.publish(Event::WindowOpened(WindowId(1)));

        let received = rx.recv().await.unwrap();
        match received {
            Event::WindowOpened(id) => assert_eq!(id, WindowId(1)),
            _ => panic!("unexpected event variant"),
        }
    }

    #[tokio::test]
    async fn multiple_subscribers_receive_same_event() {
        let bus = EventBus::new(16);
        let mut rx1 = bus.subscribe();
        let mut rx2 = bus.subscribe();

        bus.publish(Event::ThemeChanged("dracula".into()));

        assert!(matches!(rx1.recv().await.unwrap(), Event::ThemeChanged(_)));
        assert!(matches!(rx2.recv().await.unwrap(), Event::ThemeChanged(_)));
    }

    #[tokio::test]
    async fn no_subscribers_does_not_panic() {
        let bus = EventBus::new(4);
        // subscribeせずにpublishしてもエラーにならないこと
        bus.publish(Event::WindowClosed(WindowId(99)));
    }
}
