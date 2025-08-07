use rust_tcp_test::server::TcpServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let server = TcpServer::new("127.0.0.1:7777".to_string());
    
    println!("Starting TCP server on 127.0.0.1:7777");
    println!("Press Ctrl+C to stop");
    
    // Note: Stats reporting disabled due to server not implementing Clone
    // This would require Arc<TcpServer> wrapper for shared access
    println!("Server running... (stats reporting disabled)");
    
    server.start().await?;
    Ok(())
}