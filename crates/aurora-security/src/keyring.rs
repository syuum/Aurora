use aurora_core::error::Result;
use std::collections::HashMap;
use rand::Rng;
use base64::{Engine, engine::general_purpose};

#[derive(Debug, Clone)]
pub struct KeyPair {
    pub id: String,
    pub public_key: String,
    pub private_key_encrypted: Option<String>, // Never store plaintext
}

pub struct Keyring {
    keys: HashMap<String, KeyPair>,
}

impl Keyring {
    pub fn new() -> Result<Self> {
        Ok(Self {
            keys: HashMap::new(),
        })
    }

    pub fn generate_keypair(&mut self, key_id: &str) -> Result<KeyPair> {
        // In a real implementation, use RSA key generation
        let mut rng = rand::thread_rng();
        let random_bytes: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
        
        let public_key = general_purpose::STANDARD.encode(&random_bytes);
        let keypair = KeyPair {
            id: key_id.to_string(),
            public_key,
            private_key_encrypted: None,
        };

        self.keys.insert(key_id.to_string(), keypair.clone());
        Ok(keypair)
    }

    pub fn get_public_key(&self, key_id: &str) -> Result<String> {
        self.keys
            .get(key_id)
            .map(|kp| kp.public_key.clone())
            .ok_or_else(|| aurora_core::error::AuroraError::Plugin(
                format!("Key not found: {}", key_id),
            ))
    }

    pub fn list_keys(&self) -> Vec<String> {
        self.keys.keys().cloned().collect()
    }

    pub fn delete_key(&mut self, key_id: &str) -> Result<()> {
        self.keys.remove(key_id);
        Ok(())
    }
}
