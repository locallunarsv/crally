use crate::core::registry::Module;
use crate::core::event::Event;
use crate::events::EventPayload;
use crate::events::dns::DnsResolved;
use async_trait::async_trait;
use std::collections::HashMap;

pub struct DNSModule;

impl DNSModule {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Module for DNSModule {
    fn name(&self) -> &str { "dns" }

    fn subscribed_events(&self) -> Vec<String> {
        vec!["domain.added".to_string()]
    }

    async fn handle(&self, event: Event) -> Vec<Event> {
        let mut data = HashMap::new();
        data.insert("ip".to_string(), serde_json::json!("127.0.0.1"));

        // ✅ FIX: isi semua field struct
        let payload = EventPayload::DnsResolved(DnsResolved {
            domain: "example.com".to_string(),   // 👈 WAJIB
            ip: "127.0.0.1".to_string(),
        });

        let new_event = Event::new_child(
            "dns.resolved",
            self.name(),
            &event,
            data,
            Some(payload),
        );

        vec![new_event]
    }
}