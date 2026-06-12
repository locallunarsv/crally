use tokio::sync::mpsc;

use crate::core::event::Event;
use crate::core::registry::ModuleRegistry;
use crate::core::bus::EventBus;
use crate::core::trace::EventTree;

pub struct Dispatcher {
    registry: ModuleRegistry,
    bus: EventBus,
    receiver: mpsc::Receiver<Event>,
    pub trace_tree: EventTree,
}

impl Dispatcher {
    pub fn new(
        registry: ModuleRegistry,
        bus: EventBus,
        receiver: mpsc::Receiver<Event>,
    ) -> Self {
        Self {
            registry,
            bus,
            receiver,
            trace_tree: EventTree::new(),
        }
    }

    pub async fn run(mut self) {
        while let Some(event) = self.receiver.recv().await {
            self.handle_event(event).await;
        }

        self.trace_tree.print();
    }

    async fn handle_event(&mut self, event: Event) {
        // 1. TRACE incoming event
        self.trace_tree.add_event(event.clone());

        // 2. DEBUG LOG event masuk
        println!(
            "[DISPATCH] {} | trace={} | parent={:?}",
            event.event_type,
            event.trace_id,
            event.parent_id
        );

        // 3. PRINT payload kalau ada
        if let Some(payload) = &event.payload {
            println!("[PAYLOAD] {:?}", payload);
        }

        let subscribers = self.registry.get_subscribers(&event.event_type);

        for module in subscribers {
            let new_events = module.handle(event.clone()).await;

            for new_event in new_events {
                // 4. TRACE child event juga
                self.trace_tree.add_event(new_event.clone());

                // 5. DEBUG child event
                println!(
                    "[EMIT] {} | trace={} | parent={:?}",
                    new_event.event_type,
                    new_event.trace_id,
                    new_event.parent_id
                );

                if let Some(payload) = &new_event.payload {
                    println!("[PAYLOAD CHILD] {:?}", payload);
                }

                self.bus.publish(new_event).await;
            }
        }
    }
}