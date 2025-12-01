use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Represents an SCXML event
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub name: String,
    pub data: Option<serde_json::Value>,
}

impl Event {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data: None,
        }
    }

    pub fn with_data(name: impl Into<String>, data: serde_json::Value) -> Self {
        Self {
            name: name.into(),
            data: Some(data),
        }
    }
}

/// SCXML state identifier
#[derive(Clone, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct StateId(pub String);

/// Transition condition result
#[derive(Clone, Debug, Copy)]
pub enum ConditionResult {
    True,
    False,
    Error,
}

/// Actions to execute in a state
#[derive(Clone, Debug)]
pub enum Action {
    Log(String),
    Assign { location: String, value: serde_json::Value },
    Send { event: Event, target: Option<String>, delay: Option<u64> },
    Invoke { id: String, src: String, params: HashMap<String, serde_json::Value> },
}

/// Represents a single SCXML transition
#[derive(Clone, Debug)]
pub struct Transition {
    pub event: Option<String>,
    pub cond: Option<String>,
    pub target: StateId,
    pub actions: Vec<Action>,
}

/// SCXML State representation
#[derive(Clone, Debug)]
pub struct State {
    pub id: StateId,
    pub states: Vec<State>,           // Child states (for hierarchical)
    pub transitions: Vec<Transition>,
    pub on_entry: Vec<Action>,
    pub on_exit: Vec<Action>,
    pub is_final: bool,
}

/// The complete SCXML document
#[derive(Clone, Debug)]
pub struct ScxmlDocument {
    pub initial: StateId,
    pub datamodel: HashMap<String, serde_json::Value>,
    pub states: HashMap<StateId, State>,
}

