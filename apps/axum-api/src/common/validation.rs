use serde::{Deserialize, Deserializer};
use serde_json::Value;
use validator::ValidationError;

pub fn deserialize_present<'de, D>(deserializer: D) -> Result<Option<Value>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Value::deserialize(deserializer)?;
    Ok(Some(val))
}

pub fn validate_prohibited(_value: &Value) -> Result<(), ValidationError> {
    Err(ValidationError::new("prohibited"))
}
