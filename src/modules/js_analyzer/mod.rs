use crate::core::registry::Module;
use crate::core::event::Event;
use crate::events::EventPayload;
use crate::events::javascript::JsAnalysisDone;
use async_trait::async_trait;
use std::collections::HashMap;

pub struct JSAnalyzerModule;

impl JSAnalyzerModule {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Module for JSAnalyzerModule {
    fn name(&self) -> &str {
        "js_analyzer"
    }

    fn subscribed_events(&self) -> Vec<String> {
        vec!["page.crawled".to_string()]
    }

    async fn handle(&self, event: Event) -> Vec<Event> {
        let mut data = HashMap::new();
        data.insert(
            "js_features".to_string(),
            serde_json::json!(["eval", "document.write"]),
        );

        // ✅ payload wajib diisi
        let payload = EventPayload::JsAnalysisDone(JsAnalysisDone {
            script_count: 2,
        });

        let new_event = Event::new_child(
            "js.analysis.done",
            self.name(),
            &event,
            data,
            Some(payload),
        );

        vec![new_event]
    }
}