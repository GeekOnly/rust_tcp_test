use crate::message::{NetworkMessage, MessageType};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio::time::{timeout, Duration};
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("Connection failed: {0}")]
    Connection(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] bincode::Error),
    #[error("Timeout")]
    Timeout,
    #[error("Disconnected")]
    Disconnected,
}

pub type Result<T> = std::result::Result<T, ClientError>;

pub struct TcpClient {
    client_id: String,
    stream: Option<TcpStream>,
    stats: Arc<RwLock<ClientStats>>,
}

#[derive(Debug, Default, Clone)]
pub struct ClientStats {
    pub messages_sent: u64,
    pub messages_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub connection_time: Option<std::time::SystemTime>,
    pub last_ping_latency_ms: u64,
    pub average_latency_ms: f64,
    pub latency_samples: Vec<u64>,
    pub reconnection_attempts: u32,
    pub last_error: Option<String>,
}

impl TcpClient {
    pub fn new() -> Self {
        Self {
            client_id: Uuid::new_v4().to_string(),
            stream: None,
            stats: Arc::new(RwLock::new(ClientStats::default())),
        }
    }
    
    pub fn with_client_id(client_id: String) -> Self {
        Self {
            client_id,
            stream: None,
            stats: Arc::new(RwLock::new(ClientStats::default())),
        }
    }
    
    pub async fn connect(&mut self, address: &str) -> Result<()> {
        self.connect_with_retry(address, 3).await
    }
    
    pub async fn connect_with_retry(&mut self, address: &str, max_retries: u32) -> Result<()> {
        let mut attempts = 0;
        
        while attempts < max_retries {
            log::info!("Connecting to {} (attempt {}/{})", address, attempts + 1, max_retries);
            
            match timeout(Duration::from_secs(10), TcpStream::connect(address)).await {
                Ok(Ok(stream)) => {
                    self.stream = Some(stream);
                    
                    // Update connection time and stats
                    {
                        let mut stats = self.stats.write().await;
                        stats.connection_time = Some(std::time::SystemTime::now());
                        stats.reconnection_attempts = attempts;
                        stats.last_error = None;
                    }
                    
                    // Send initial connect message
                    let connect_msg = NetworkMessage::connect(self.client_id.clone());
                    if let Err(e) = self.send_message(connect_msg).await {
                        let mut stats = self.stats.write().await;
                        stats.last_error = Some(format!("Failed to send connect message: {}", e));
                        return Err(e);
                    }
                    
                    log::info!("Connected successfully with client ID: {}", self.client_id);
                    return Ok(());
                }
                Ok(Err(e)) => {
                    attempts += 1;
                    let mut stats = self.stats.write().await;
                    stats.last_error = Some(format!("Connection failed: {}", e));
                    
                    if attempts < max_retries {
                        log::warn!("Connection attempt {} failed: {}. Retrying in 2 seconds...", attempts, e);
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    } else {
                        return Err(ClientError::Connection(e));
                    }
                }
                Err(_) => {
                    attempts += 1;
                    let mut stats = self.stats.write().await;
                    stats.last_error = Some("Connection timeout".to_string());
                    
                    if attempts < max_retries {
                        log::warn!("Connection attempt {} timed out. Retrying in 2 seconds...", attempts);
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    } else {
                        return Err(ClientError::Timeout);
                    }
                }
            }
        }
        
        Err(ClientError::Connection(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "Max connection attempts exceeded"
        )))
    }
    
    pub async fn send_message(&mut self, message: NetworkMessage) -> Result<()> {
        if let Some(ref mut stream) = self.stream {
            let bytes = message.to_bytes()?;
            let length = bytes.len() as u32;
            
            // Validate message size (max 10MB)
            if length > 10 * 1024 * 1024 {
                return Err(ClientError::Connection(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Message too large (max 10MB)"
                )));
            }
            
            // Send length first (4 bytes), then data
            stream.write_u32(length).await?;
            stream.write_all(&bytes).await?;
            stream.flush().await?;
            
            // Update stats
            {
                let mut stats = self.stats.write().await;
                stats.messages_sent += 1;
                stats.bytes_sent += (4 + bytes.len()) as u64;
            }
            
            log::debug!("Sent message: {}", message);
            Ok(())
        } else {
            Err(ClientError::Disconnected)
        }
    }
    
    pub async fn receive_message(&mut self) -> Result<NetworkMessage> {
        if let Some(ref mut stream) = self.stream {
            // Read message length (4 bytes)
            let length = timeout(Duration::from_secs(30), stream.read_u32())
                .await
                .map_err(|_| ClientError::Timeout)?
                .map_err(ClientError::Connection)?;
            
            if length > 1024 * 1024 { // 1MB max message size
                return Err(ClientError::Connection(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Message too large"
                )));
            }
            
            // Read message data
            let mut buffer = vec![0u8; length as usize];
            stream.read_exact(&mut buffer).await?;
            
            let message = NetworkMessage::from_bytes(&buffer)?;
            
            // Update stats
            {
                let mut stats = self.stats.write().await;
                stats.messages_received += 1;
                stats.bytes_received += (4 + length) as u64;
            }
            
            log::debug!("Received message: {}", message);
            Ok(message)
        } else {
            Err(ClientError::Disconnected)
        }
    }
    
    pub async fn ping(&mut self) -> Result<u64> {
        let ping_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
            
        let ping_msg = NetworkMessage::ping(
            ping_time as u32, 
            self.client_id.clone()
        );
        
        self.send_message(ping_msg).await?;
        
        // Wait for pong response
        let response = self.receive_message().await?;
        
        if matches!(response.message_type, MessageType::Pong) {
            let current_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64;
                
            let latency = current_time - ping_time;
            
            // Update latency stats
            {
                let mut stats = self.stats.write().await;
                stats.last_ping_latency_ms = latency;
                stats.latency_samples.push(latency);
                
                // Keep only last 100 samples
                if stats.latency_samples.len() > 100 {
                    stats.latency_samples.remove(0);
                }
                
                // Calculate average
                let sum: u64 = stats.latency_samples.iter().sum();
                stats.average_latency_ms = sum as f64 / stats.latency_samples.len() as f64;
            }
            
            Ok(latency)
        } else {
            Err(ClientError::Connection(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Expected pong response"
            )))
        }
    }
    
    pub async fn send_text(&mut self, text: String) -> Result<()> {
        let msg = NetworkMessage::text_message(
            rand::random::<u32>(),
            self.client_id.clone(),
            text
        );
        self.send_message(msg).await
    }
    
    pub async fn send_data(&mut self, data: Vec<u8>) -> Result<()> {
        let msg = NetworkMessage::new(
            rand::random::<u32>(),
            self.client_id.clone(),
            MessageType::Data(data)
        );
        self.send_message(msg).await
    }
    
    /// Perform health check by sending ping and measuring response time
    pub async fn health_check(&mut self) -> Result<bool> {
        match self.ping().await {
            Ok(latency) => {
                // Consider healthy if latency is under 5 seconds
                Ok(latency < 5000)
            }
            Err(_) => Ok(false)
        }
    }
    
    /// Get comprehensive client statistics
    pub async fn get_stats(&self) -> ClientStats {
        self.stats.read().await.clone()
    }
    
    pub async fn disconnect(&mut self) -> Result<()> {
        if self.stream.is_some() {
            let disconnect_msg = NetworkMessage::new(
                0,
                self.client_id.clone(),
                MessageType::Disconnect
            );
            
            // Try to send disconnect message (ignore errors)
            let _ = self.send_message(disconnect_msg).await;
            
            self.stream = None;
            log::info!("Disconnected");
        }
        Ok(())
    }
    
    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }
    
    pub fn client_id(&self) -> &str {
        &self.client_id
    }
}

impl Drop for TcpClient {
    fn drop(&mut self) {
        // Attempt graceful disconnect
        if self.stream.is_some() {
            log::warn!("Client dropped without explicit disconnect");
        }
    }
}