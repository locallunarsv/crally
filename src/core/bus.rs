use tokio::sync::mpsc;
use crate::core::event::Event;

/// EventBus struct wraps an async mpsc Sender
#[derive(Clone)]
pub struct EventBus {
    sender: mpsc::Sender<Event>,
}

impl EventBus {
    /// Create a new EventBus with the given sender
    pub fn new(sender: mpsc::Sender<Event>) -> Self {
        Self { sender }
    }

    /// Publish an event asynchronously
    pub async fn publish(&self, event: Event) {
        // Ignore if receiver dropped
        let _ = self.sender.send(event).await;
    }

    /// Return a clone of the sender (optional utility)
    pub fn sender(&self) -> mpsc::Sender<Event> {
        self.sender.clone()
    }
}