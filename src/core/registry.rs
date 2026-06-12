use std::collections::HashMap;
use crate::core::event::Event;
use async_trait::async_trait;

/// Trait Module untuk semua plugin
#[async_trait]
pub trait Module: Send + Sync {
    /// Nama module
    fn name(&self) -> &str;

    /// List event_type yang module subscribe
    fn subscribed_events(&self) -> Vec<String>;

    /// Handle event async, return new events
    async fn handle(&self, event: Event) -> Vec<Event>;
}

/// Registry menyimpan semua module
pub struct ModuleRegistry {
    modules: HashMap<String, Box<dyn Module>>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
        }
    }

    /// Tambah module ke registry
    pub fn register_module(&mut self, module: Box<dyn Module>) {
        let name = module.name().to_string();
        self.modules.insert(name, module);
    }

    /// Ambil module yang subscribe ke event tertentu
    pub fn get_subscribers(&self, event_type: &str) -> Vec<&Box<dyn Module>> {
        self.modules
            .values()
            .filter(|m| m.subscribed_events().contains(&event_type.to_string()))
            .collect()
    }

    /// Opsional: list semua module
    pub fn list_modules(&self) -> Vec<String> {
        self.modules.keys().cloned().collect()
    }
}