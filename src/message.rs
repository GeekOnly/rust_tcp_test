use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    Ping,
    Pong,
    Connect,
    Disconnect,
    Data(Vec<u8>),
    Text(String),
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkMessage {
    pub id: u32,
    pub timestamp: u64,
    pub client_id: String,
    pub message_type: MessageType,
}

impl NetworkMessage {
    pub fn new(id: u32, client_id: String, message_type: MessageType) -> Self {
        Self {
            id,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            client_id,
            message_type,
        }
    }
    
    pub fn ping(id: u32, client_id: String) -> Self {
        Self::new(id, client_id, MessageType::Ping)
    }
    
    pub fn pong(id: u32, client_id: String) -> Self {
        Self::new(id, client_id, MessageType::Pong)
    }
    
    pub fn connect(client_id: String) -> Self {
        Self::new(0, client_id, MessageType::Connect)
    }
    
    pub fn text_message(id: u32, client_id: String, text: String) -> Self {
        Self::new(id, client_id, MessageType::Text(text))
    }
    
        /// Serialize message to bytes using bincode (compact binary format)
    /// 
    /// # Returns
    /// - `Ok(Vec<u8>)` - Serialized message bytes
    /// - `Err(bincode::Error)` - Serialization error
    pub fn to_bytes(&self) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(self)
    }
    
    /// Deserialize message from bytes
    /// 
    /// # Arguments
    /// - `bytes` - Raw message bytes to deserialize
    /// 
    /// # Returns
    /// - `Ok(NetworkMessage)` - Deserialized message
    /// - `Err(bincode::Error)` - Deserialization error
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, bincode::Error> {
        bincode::deserialize(bytes)
    }
    
    /// Serialize to JSON (human readable, for debugging)
    /// 
    /// # Returns
    /// - `Ok(String)` - JSON representation
    /// - `Err(serde_json::Error)` - JSON serialization error
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
    
    /// Calculate latency if this is a pong response to ping
    /// 
    /// # Arguments
    /// - `original_timestamp` - Original ping timestamp
    /// 
    /// # Returns
    /// Latency in milliseconds
    pub fn calculate_latency_ms(&self, original_timestamp: u64) -> u64 {
        self.timestamp.saturating_sub(original_timestamp)
    }
}

impl fmt::Display for NetworkMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {} -> {:?}", 
               self.timestamp, self.client_id, self.message_type)
    }
}