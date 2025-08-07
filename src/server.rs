use crate::message::{NetworkMessage, MessageType};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, RwLock};
use tokio::time::timeout;
use uuid::Uuid;

#[derive(Clone)]
pub struct TcpServer {
    address: String,
    clients: Arc<RwLock<HashMap<String, ClientConnection>>>,
    broadcast_sender: broadcast::Sender<NetworkMessage>,
    stats: Arc<RwLock<ServerStats>>,
}

#[derive(Debug)]
pub struct ClientConnection {
    pub id: String,
    pub stream: Arc<RwLock<TcpStream>>,
    pub connected_at: std::time::SystemTime,
}

#[derive(Debug, Default, Clone)]
pub struct ServerStats {
    pub clients_connected: u64,
    pub clients_total: u64,
    pub messages_processed: u64,
    pub bytes_processed: u64,
    pub uptime_seconds: u64,
    pub start_time: Option<std::time::SystemTime>,
}

impl TcpServer {
    pub fn new(address: String) -> Self {
        let (broadcast_sender, _) = broadcast::channel(1000);
        
        Self {
            address,
            clients: Arc::new(RwLock::new(HashMap::new())),
            broadcast_sender,
            stats: Arc::new(RwLock::new(ServerStats {
                start_time: Some(std::time::SystemTime::now()),
                ..Default::default()
            })),
        }
    }
    
    pub async fn start(&self) -> tokio::io::Result<()> {
        let listener = TcpListener::bind(&self.address).await?;
        log::info!("TCP Server listening on {}", self.address);
        
        loop {
            match listener.accept().await {
                Ok((stream, addr)) => {
                    log::info!("New connection from: {}", addr);
                    
                    let clients = Arc::clone(&self.clients);
                    let broadcast_sender = self.broadcast_sender.clone();
                    let stats = Arc::clone(&self.stats);
                    
                    tokio::spawn(async move {
                        if let Err(e) = Self::handle_client(
                            stream, 
                            clients, 
                            broadcast_sender,
                            stats
                        ).await {
                            log::error!("Client error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    log::error!("Failed to accept connection: {}", e);
                }
            }
        }
    }
    
    async fn handle_client(
        stream: TcpStream,
        clients: Arc<RwLock<HashMap<String, ClientConnection>>>,
        broadcast_sender: broadcast::Sender<NetworkMessage>,
        stats: Arc<RwLock<ServerStats>>,
    ) -> tokio::io::Result<()> {
        let client_id = Uuid::new_v4().to_string();
        let stream = Arc::new(RwLock::new(stream));
        
        // Add client to connections
        {
            let connection = ClientConnection {
                id: client_id.clone(),
                stream: Arc::clone(&stream),
                connected_at: std::time::SystemTime::now(),
            };
            
            let mut clients_guard = clients.write().await;
            clients_guard.insert(client_id.clone(), connection);
            
            // Update stats
            let mut stats_guard = stats.write().await;
            stats_guard.clients_connected += 1;
            stats_guard.clients_total += 1;
        }
        
        let mut broadcast_receiver = broadcast_sender.subscribe();
        
        // Spawn broadcast handler
        let client_id_clone = client_id.clone();
        let stream_for_broadcast = Arc::clone(&stream);
        tokio::spawn(async move {
            while let Ok(msg) = broadcast_receiver.recv().await {
                if msg.client_id != client_id_clone {
                    if let Ok(bytes) = msg.to_bytes() {
                        let length = bytes.len() as u32;
                        let mut stream_guard = stream_for_broadcast.write().await;
                        if stream_guard.write_u32(length).await.is_ok() {
                            let _ = stream_guard.write_all(&bytes).await;
                            let _ = stream_guard.flush().await;
                        }
                    }
                }
            }
        });
        
        // Main message handling loop
        loop {
            let length = {
                let mut stream_guard = stream.write().await;
                match timeout(
                    tokio::time::Duration::from_secs(60), 
                    stream_guard.read_u32()
                ).await {
                    Ok(Ok(length)) => length,
                    Ok(Err(_)) | Err(_) => {
                        log::info!("Client {} disconnected", client_id);
                        break;
                    }
                }
            };
            
            if length > 1024 * 1024 { // 1MB limit
                log::warn!("Message too large: {} bytes", length);
                break;
            }
            
            let mut buffer = vec![0u8; length as usize];
            {
                let mut stream_guard = stream.write().await;
                if stream_guard.read_exact(&mut buffer).await.is_err() {
                    break;
                }
            }
            
            match NetworkMessage::from_bytes(&buffer) {
                Ok(message) => {
                    log::debug!("Received from {}: {}", client_id, message);
                    
                    // Update stats
                    {
                        let mut stats_guard = stats.write().await;
                        stats_guard.messages_processed += 1;
                        stats_guard.bytes_processed += (4 + length) as u64;
                    }
                    
                    // Handle different message types
                    match &message.message_type {
                        MessageType::Ping => {
                            // Respond with pong
                            let pong = NetworkMessage::pong(
                                message.id, 
                                client_id.clone()
                            );
                            
                            if let Ok(pong_bytes) = pong.to_bytes() {
                                let pong_len = pong_bytes.len() as u32;
                                let mut stream_guard = stream.write().await;
                                if stream_guard.write_u32(pong_len).await.is_ok() {
                                    let _ = stream_guard.write_all(&pong_bytes).await;
                                    let _ = stream_guard.flush().await;
                                }
                            }
                        }
                        MessageType::Connect => {
                            log::info!("Client {} connected", message.client_id);
                        }
                        MessageType::Disconnect => {
                            log::info!("Client {} disconnecting", message.client_id);
                            break;
                        }
                        MessageType::Text(_) | MessageType::Data(_) => {
                            // Broadcast to other clients
                            let _ = broadcast_sender.send(message);
                        }
                        _ => {
                            // Handle other message types
                        }
                    }
                }
                Err(e) => {
                    log::error!("Failed to deserialize message: {}", e);
                    break;
                }
            }
        }
        
        // Cleanup client connection
        {
            let mut clients_guard = clients.write().await;
            clients_guard.remove(&client_id);
            
            let mut stats_guard = stats.write().await;
            stats_guard.clients_connected = stats_guard.clients_connected.saturating_sub(1);
        }
        
        Ok(())
    }
    
    pub async fn get_stats(&self) -> ServerStats {
        let mut stats = self.stats.read().await.clone();
        
        if let Some(start_time) = stats.start_time {
            stats.uptime_seconds = std::time::SystemTime::now()
                .duration_since(start_time)
                .unwrap_or_default()
                .as_secs();
        }
        
        stats
    }
    
    pub async fn get_connected_clients(&self) -> Vec<String> {
        self.clients.read().await.keys().cloned().collect()
    }
    
    pub async fn broadcast_message(&self, message: NetworkMessage) -> Result<(), broadcast::error::SendError<NetworkMessage>> {
        self.broadcast_sender.send(message).map(|_| ())
    }
}