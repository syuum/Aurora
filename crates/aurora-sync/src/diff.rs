use serde_json::Value;

pub struct DiffEngine;

impl DiffEngine {
    pub fn calculate_diff(original: &Value, modified: &Value) -> Value {
        match (original, modified) {
            (Value::Object(orig), Value::Object(modified)) => {
                let mut changes = serde_json::Map::new();
                
                // Check for additions and modifications
                for (key, modified_val) in modified.iter() {
                    if let Some(orig_val) = orig.get(key) {
                        if orig_val != modified_val {
                            changes.insert(key.clone(), Self::calculate_diff(orig_val, modified_val));
                        }
                    } else {
                        changes.insert(format!("added_{}", key), modified_val.clone());
                    }
                }
                
                // Check for deletions
                for key in orig.keys() {
                    if !modified.contains_key(key) {
                        changes.insert(format!("deleted_{}", key), Value::Null);
                    }
                }
                
                Value::Object(changes)
            }
            _ if original != modified => modified.clone(),
            _ => Value::Null,
        }
    }

    pub fn apply_diff(original: &Value, diff: &Value) -> Value {
        // Simple application of diff
        match (original, diff) {
            (Value::Object(orig), Value::Object(changes)) => {
                let mut result = orig.clone();
                
                for (key, value) in changes.iter() {
                    if key.starts_with("deleted_") {
                        let actual_key = key.strip_prefix("deleted_").unwrap();
                        result.remove(actual_key);
                    } else if key.starts_with("added_") {
                        let actual_key = key.strip_prefix("added_").unwrap();
                        result.insert(actual_key.to_string(), value.clone());
                    } else {
                        result.insert(key.clone(), value.clone());
                    }
                }
                
                Value::Object(result)
            }
            _ => diff.clone(),
        }
    }
}
