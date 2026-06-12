mod core;
mod engine;
mod modules;
mod events;

use std::collections::HashMap;
use crate::modules::crawler::CrawlerModule;
use crate::modules::dns::DNSModule;
use crate::modules::endpoint::EndpointModule;
use crate::modules::js_analyzer::JSAnalyzerModule;
use crate::modules::listener::ListenerModule;
use crate::core::registry::ModuleRegistry;
use crate::core::bus::EventBus;
use crate::core::dispatcher::Dispatcher;
use crate::core::event::Event;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    // ====== Setup event channel ======
    let (tx, rx) = mpsc::channel(100);
    let bus = EventBus::new(tx.clone());
    let mut registry = ModuleRegistry::new();

    // ====== Register modules ======
    registry.register_module(Box::new(CrawlerModule::new()));
    registry.register_module(Box::new(ListenerModule::new()));
    registry.register_module(Box::new(DNSModule::new()));
    registry.register_module(Box::new(EndpointModule::new()));
    registry.register_module(Box::new(JSAnalyzerModule::new()));

    // ====== Start dispatcher ======
    let dispatcher = Dispatcher::new(registry, bus.clone(), rx);
    tokio::spawn(async move {
        dispatcher.run().await;
    });

    // ====== Seed initial event ======
    let seed_event = Event::new_root(
        "domain.added",
        "main",
        HashMap::new(),
        None
    );

    // publish ke bus
    bus.publish(seed_event).await;

    // ====== Keep runtime alive a bit to see output ======
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
}