use serde_json::Value;

pub struct MessageSerializer;

impl MessageSerializer {
    pub fn serialize(msg: &Value) -> std::io::Result<Vec<u8>> {
        Ok(serde_json::to_vec(msg)?)
    }

    pub fn deserialize(data: &[u8]) -> std::io::Result<Value> {
        Ok(serde_json::from_slice(data)?)
    }
}
