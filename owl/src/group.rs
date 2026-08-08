use std::collections::HashMap;

pub struct GroupManager {
    groups: HashMap<String, Vec<String>>,
}

impl GroupManager {
    pub fn new() -> Self {
        Self {
            groups: HashMap::new(),
        }
    }

    pub fn add(&mut self, group: &str, task_name: &str) {
        self.groups
            .entry(group.to_string())
            .or_default()
            .push(task_name.to_string());
    }

    pub fn remove(&mut self, group: &str, task_name: &str) {
        if let Some(members) = self.groups.get_mut(group) {
            members.retain(|n| n != task_name);
            if members.is_empty() {
                self.groups.remove(group);
            }
        }
    }

    pub fn members(&self, group: &str) -> Vec<String> {
        self.groups.get(group).cloned().unwrap_or_default()
    }

    pub fn groups(&self) -> Vec<String> {
        self.groups.keys().cloned().collect()
    }

    pub fn clear(&mut self) {
        self.groups.clear();
    }
}

impl Default for GroupManager {
    fn default() -> Self {
        Self::new()
    }
}
