use tokio::sync::mpsc;
use std::collections::HashMap;

use crate::core::bus::EventBus;
use crate::core::dispatcher::Dispatcher;
use crate::core::registry::ModuleRegistry;
use crate::core::event::Event;

/// Runtime utama Crally
pub struct Runtime;

impl Runtime {
    pub async fn start() {
        // =========================
        // 1. Create channel (event pipeline)
        // =========================
        let (tx, rx) = mpsc::channel::<Event>(100);

        // =========================
        // 2. Init core components
        // =========================
        let bus = EventBus::new(tx);
        let registry = ModuleRegistry::new();

        // =========================
        // 3. Init dispatcher
        // =========================
        let dispatcher = Dispatcher::new(registry, bus.clone(), rx);

        // =========================
        // 4. Start dispatcher loop
        // =========================
        tokio::spawn(async move {
            dispatcher.run().await;
        });

        // =========================
        // 5. Seed event (entry point)
        // =========================
        let seed_event = Event::new_root(
            "domain.added",
            "runtime",
            HashMap::new(),
            None, // no payload for root event
        );

        bus.publish(seed_event).await;
    }
}