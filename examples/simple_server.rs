use rust_tcp_test::server::TcpServer;
use rust_tcp_test::message::{NetworkMessage, MessageType};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let server = TcpServer::new("127.0.0.1:7777".to_string());
    
    println!("Starting TCP server on 127.0.0.1:7777");
    println!("Press Ctrl+C to stop");
    
    // Start stats reporting task
    let server_clone = server.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(10));
        loop {
            interval.tick().await;
            let stats = server_clone.get_stats().await;
            println!("Server Stats: Clients: {}, Messages: {}, Bytes: {}",
                     stats.clients_connected, stats.messages_processed, stats.bytes_processed);
        }
    });
    
    server.start().await?;
    Ok(())
}