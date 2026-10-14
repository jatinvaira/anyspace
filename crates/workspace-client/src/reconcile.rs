use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesiredState {
    Running,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservedState {
    Starting,
    Running,
    Stopped,
    Unhealthy,
    Unknown,
}

#[derive(Debug, Default)]
pub struct WorkspaceReconcile {
    desired: HashMap<String, DesiredState>,
    observed: HashMap<String, ObservedState>,
    pending: HashMap<String, DesiredState>,
}

impl WorkspaceReconcile {
    pub fn set_desired(&mut self, name: &str, desired: DesiredState) {
        self.desired.insert(name.to_string(), desired);
        self.pending.insert(name.to_string(), desired);
    }

    pub fn apply_observed(&mut self, name: &str, observed: ObservedState) {
        self.observed.insert(name.to_string(), observed);
        self.pending.remove(name);
    }

    pub fn mark_unknown(&mut self, name: &str) {
        self.observed.insert(name.to_string(), ObservedState::Unknown);
        self.pending.remove(name);
    }

    pub fn desired(&self, name: &str) -> Option<DesiredState> {
        self.desired.get(name).copied()
    }

    pub fn observed(&self, name: &str) -> Option<ObservedState> {
        self.observed.get(name).copied()
    }

    pub fn is_pending(&self, name: &str) -> bool {
        self.pending.contains_key(name)
    }
}
