use crate::core::event::Event;

#[derive(Debug)]
pub struct EventNode {
    pub event: Event,
    pub children: Vec<EventNode>,
}

#[derive(Debug)]
pub struct EventTree {
    pub roots: Vec<EventNode>,
}

impl EventTree {
    pub fn new() -> Self {
        Self {
            roots: vec![],
        }
    }

    /// Add event into tree based on parent_id
    pub fn add_event(&mut self, event: Event) {
        if let Some(parent_id) = &event.parent_id {
            if let Some(node) = self.find_node_mut(parent_id) {
                node.children.push(EventNode { event, children: vec![] });
                return;
            }
        }

        self.roots.push(EventNode { event, children: vec![] });
    }

    /// Recursive search for parent node
    fn find_node_mut<'a>(
        &'a mut self,
        id: &str,
    ) -> Option<&'a mut EventNode> {
        let mut stack: Vec<&mut EventNode> = self.roots.iter_mut().collect();

        while let Some(node) = stack.pop() {
            if node.event.id == id {
                return Some(node);
            }
            for child in node.children.iter_mut() {
                stack.push(child);
            }
        }
        None
    }

    /// Print tree in CLI-friendly format
    pub fn print(&self) {
        for root in &self.roots {
            self.print_node(root, 0);
        }
    }

    fn print_node(&self, node: &EventNode, depth: usize) {
        let indent = "  ".repeat(depth);
        let prefix = if node.children.is_empty() { "└─" } else { "├─" };

        println!(
            "{}{} [{}] {} trace={}",
            indent,
            prefix,
            node.event.source,
            node.event.event_type,
            node.event.trace_id
        );

        for child in &node.children {
            self.print_node(child, depth + 1);
        }
    }
}