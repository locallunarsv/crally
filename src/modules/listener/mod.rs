use crate::core::registry::Module;
use crate::core::event::Event;
use async_trait::async_trait;
use std::collections::HashMap;
use crate::core::log::log;

pub struct ListenerModule;

impl ListenerModule { pub fn new() -> Self { Self } }

#[async_trait]
impl Module for ListenerModule {
    fn name(&self) -> &str { "listener" }

    fn subscribed_events(&self) -> Vec<String> {
        vec![
            "domain.added".to_string(),
            "dns.resolved".to_string(),
            "page.crawled".to_string(),
            "endpoint.discovered".to_string(),
            "js.analysis.done".to_string(),
        ]
    }

    async fn handle(&self, event: Event) -> Vec<Event> {
        log(self.name(), &event.event_type, &event.trace_id);
        vec![]
    }
}