use crate::core::registry::Module;
use crate::core::event::Event;
use crate::events::EventPayload;   // enum
use crate::events::endpoints::EndpointDiscovered;
use async_trait::async_trait;
use std::collections::HashMap;

pub struct EndpointModule;

impl EndpointModule { 
    pub fn new() -> Self { Self } 
}

#[async_trait]
impl Module for EndpointModule {
    fn name(&self) -> &str { "endpoint" }

    fn subscribed_events(&self) -> Vec<String> {
        vec!["page.crawled".to_string()]
    }

    async fn handle(&self, event: Event) -> Vec<Event> {
        let mut data = HashMap::new();
        data.insert("endpoint".to_string(), serde_json::json!("/api/v1/users"));

        // ✅ payload sesuai struct
        let payload = EventPayload::EndpointDiscovered(EndpointDiscovered {
            url: "https://example.com".into(),
        });

        let new_event = Event::new_child(
            "endpoint.discovered",
            self.name(),
            &event,
            data,
            Some(payload),
        );

        vec![new_event]
    }
}