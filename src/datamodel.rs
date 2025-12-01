use crate::error::{Result, ScxmlError};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Data model context for SCXML execution
pub struct DataModel {
    data: HashMap<String, Value>,
}

impl DataModel {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn from_initial(initial: HashMap<String, Value>) -> Self {
        Self {
            data: initial,
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.data.get(name)
    }

    pub fn set(&mut self, name: impl Into<String>, value: Value) {
        self.data.insert(name.into(), value);
    }

    pub fn assign(&mut self, location: &str, value: Value) -> Result<()> {
        // Support nested assignments with dot notation
        let parts: Vec<&str> = location.split('.').collect();
        
        if parts.is_empty() {
            return Err(ScxmlError::ExpressionError(
                "Invalid assignment location".to_string()
            ));
        }

        if parts.len() == 1 {
            self.data.insert(location.to_string(), value);
            Ok(())
        } else {
            // For now, only support simple top-level assignments
            self.data.insert(parts[0].to_string(), value);
            Ok(())
        }
    }

    pub fn evaluate_condition(&self, condition: &str) -> Result<bool> {
        // Simple condition evaluation (extensible for more complex expressions)
        match condition {
            "true" => Ok(true),
            "false" => Ok(false),
            expr if expr.contains("==") => {
                let parts: Vec<&str> = expr.split("==").collect();
                if parts.len() == 2 {
                    let left = self.data.get(parts[0].trim());
                    Ok(left.is_some())
                } else {
                    Err(ScxmlError::ExpressionError("Invalid condition".to_string()))
                }
            }
            _ => Err(ScxmlError::ExpressionError(
                format!("Unsupported condition: {}", condition)
            ))
        }
    }

    pub fn all_data(&self) -> &HashMap<String, Value> {
        &self.data
    }

    pub fn all_data_mut(&mut self) -> &mut HashMap<String, Value> {
        &mut self.data
    }
}

impl Default for DataModel {
    fn default() -> Self {
        Self::new()
    }
}

