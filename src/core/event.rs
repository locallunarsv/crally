use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;

use crate::events::EventPayload;  // import EventPayload

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Event {
    pub id: String,
    pub event_type: String,
    pub timestamp: i64,
    pub source: String,
    pub trace_id: String,
    pub parent_id: Option<String>,
    pub data: HashMap<String, serde_json::Value>,
    pub payload: Option<EventPayload>, // <-- baru
}


impl Event {
    /// Create a new root event
    pub fn new_root(
        event_type: &str,
        source: &str,
        data: HashMap<String, serde_json::Value>,
        payload: Option<EventPayload>,
    ) -> Self {
        let id = Uuid::new_v4().to_string();
        let trace_id = Uuid::new_v4().to_string();
        let timestamp = Utc::now().timestamp();

        Event {
            id,
            event_type: event_type.to_string(),
            timestamp,
            source: source.to_string(),
            trace_id,
            parent_id: None,
            data,
            payload,
        }
    }

    /// Create a child event from parent
    pub fn new_child(
        event_type: &str,
        source: &str,
        parent: &Event,
        data: HashMap<String, serde_json::Value>,
        payload: Option<EventPayload>,
    ) -> Self {
        let id = Uuid::new_v4().to_string();
        let timestamp = Utc::now().timestamp();

        Event {
            id,
            event_type: event_type.to_string(),
            timestamp,
            source: source.to_string(),
            trace_id: parent.trace_id.clone(),
            parent_id: Some(parent.id.clone()),
            data,
            payload,
        }
    }
}