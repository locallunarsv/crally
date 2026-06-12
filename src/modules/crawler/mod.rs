use crate::core::registry::Module;
use crate::core::event::Event;
use crate::events::EventPayload;
use crate::events::crawl::PageCrawled;
use async_trait::async_trait;
use std::collections::HashMap;
use crate::core::log::log;

pub struct CrawlerModule;

impl CrawlerModule {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Module for CrawlerModule {
    fn name(&self) -> &str {
        "crawler"
    }

    fn subscribed_events(&self) -> Vec<String> {
        vec!["domain.added".to_string()]
    }

    async fn handle(&self, event: Event) -> Vec<Event> {
        log(self.name(), &event.event_type, &event.trace_id);

        let mut data = HashMap::new();
        data.insert("url".to_string(), serde_json::json!("https://example.com"));

        // ✅ payload yang benar untuk crawler
        let payload = EventPayload::PageCrawled(PageCrawled {
            url: "https://example.com".to_string(),
            status: 200,
        });

        let new_event = Event::new_child(
            "page.crawled",
            self.name(),
            &event,
            data,
            Some(payload), // 👈 pakai payload yang benar
        );

        vec![new_event]
    }
}