use rust_tcp_test::{client::TcpClient, server::TcpServer};
use std::env;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        print_usage();
        return Ok(());
    }
    
    match args[1].as_str() {
        "server" => {
            let address = args.get(2).unwrap_or(&"127.0.0.1:7777".to_string()).clone();
            run_server(address).await?;
        }
        "client" => {
            let address = args.get(2).unwrap_or(&"127.0.0.1:7777".to_string()).clone();
            run_client(address).await?;
        }
        "test" => {
            run_integration_test().await?;
        }
        _ => {
            print_usage();
        }
    }
    
    Ok(())
}

fn print_usage() {
    println!("Rust TCP Test Library");
    println!("Usage:");
    println!("  cargo run server [address]    - Start TCP server (default: 127.0.0.1:7777)");
    println!("  cargo run client [address]    - Start TCP client (default: 127.0.0.1:7777)");
    println!("  cargo run test                - Run integration test");
    println!();
    println!("Examples:");
    println!("  cargo run server");
    println!("  cargo run server 0.0.0.0:8080");
    println!("  cargo run client");
    println!("  cargo run client 192.168.1.100:8080");
}

async fn run_server(address: String) -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting TCP server on {}", address);
    println!("Press Ctrl+C to stop");
    
    let server = TcpServer::new(address);
    
    // Start stats reporting task
    let stats_server = server.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(10));
        loop {
            interval.tick().await;
            let stats = stats_server.get_stats().await;
            println!("📊 Server Stats: {} clients connected, {} total clients, {} messages processed, {} bytes processed", 
                     stats.clients_connected, stats.clients_total, stats.messages_processed, stats.bytes_processed);
        }
    });
    
    server.start().await?;
    Ok(())
}async 
fn run_client(address: String) -> Result<(), Box<dyn std::error::Error>> {
    println!("Connecting to server at {}", address);
    
    let mut client = TcpClient::new();
    
    // Connect to server
    match client.connect(&address).await {
        Ok(_) => println!("Connected! Client ID: {}", client.client_id()),
        Err(e) => {
            println!("Failed to connect: {}", e);
            return Ok(());
        }
    }
    
    // Test ping functionality
    println!("\n--- Testing Ping ---");
    for i in 1..=3 {
        match client.ping().await {
            Ok(latency) => println!("Ping {}: {}ms", i, latency),
            Err(e) => println!("Ping {} failed: {}", i, e),
        }
        sleep(Duration::from_millis(500)).await;
    }
    
    // Send some test messages
    println!("\n--- Sending Messages ---");
    for i in 1..=5 {
        let message = format!("Hello from Rust client! Message #{}", i);
        match client.send_text(message.clone()).await {
            Ok(_) => println!("Sent: {}", message),
            Err(e) => println!("Failed to send message {}: {}", i, e),
        }
        sleep(Duration::from_millis(200)).await;
    }
    
    // Send binary data
    println!("\n--- Sending Binary Data ---");
    let binary_data = b"Binary data from Rust client".to_vec();
    match client.send_data(binary_data.clone()).await {
        Ok(_) => println!("Sent binary data: {} bytes", binary_data.len()),
        Err(e) => println!("Failed to send binary data: {}", e),
    }
    
    // Display final statistics
    println!("\n--- Client Statistics ---");
    let stats = client.get_stats().await;
    println!("Messages Sent: {}", stats.messages_sent);
    println!("Messages Received: {}", stats.messages_received);
    println!("Bytes Sent: {}", stats.bytes_sent);
    println!("Bytes Received: {}", stats.bytes_received);
    println!("Last Ping Latency: {}ms", stats.last_ping_latency_ms);
    println!("Average Latency: {:.2}ms", stats.average_latency_ms);
    
    if let Some(connection_time) = stats.connection_time {
        let duration = std::time::SystemTime::now()
            .duration_since(connection_time)
            .unwrap_or_default();
        println!("Connection Duration: {:.2}s", duration.as_secs_f64());
    }
    
    // Graceful disconnect
    println!("\n--- Disconnecting ---");
    client.disconnect().await?;
    println!("Disconnected successfully");
    
    Ok(())
}

async fn run_integration_test() -> Result<(), Box<dyn std::error::Error>> {
    println!("Running integration test...");
    
    // Start server in background
    let server = TcpServer::new("127.0.0.1:7778".to_string());
    let server_handle = tokio::spawn(async move {
        if let Err(e) = server.start().await {
            eprintln!("Server error: {}", e);
        }
    });
    
    // Give server time to start
    sleep(Duration::from_millis(200)).await;
    
    println!("✓ Server started");
    
    // Test multiple clients
    let mut clients = Vec::new();
    
    // Create and connect multiple clients
    for i in 0..3 {
        let mut client = TcpClient::with_client_id(format!("test-client-{}", i));
        match client.connect("127.0.0.1:7778").await {
            Ok(_) => {
                println!("✓ Client {} connected", i);
                clients.push(client);
            }
            Err(e) => {
                println!("✗ Client {} failed to connect: {}", i, e);
                return Err(e.into());
            }
        }
    }
    
    // Test ping from each client
    println!("\n--- Testing Ping from Multiple Clients ---");
    for (i, client) in clients.iter_mut().enumerate() {
        match client.ping().await {
            Ok(latency) => println!("✓ Client {} ping: {}ms", i, latency),
            Err(e) => println!("✗ Client {} ping failed: {}", i, e),
        }
    }
    
    // Test messaging
    println!("\n--- Testing Messaging ---");
    for (i, client) in clients.iter_mut().enumerate() {
        let message = format!("Test message from client {}", i);
        match client.send_text(message.clone()).await {
            Ok(_) => println!("✓ Client {} sent: {}", i, message),
            Err(e) => println!("✗ Client {} send failed: {}", i, e),
        }
    }
    
    // Wait a bit for message processing
    sleep(Duration::from_millis(100)).await;
    
    // Show final stats for each client
    println!("\n--- Final Statistics ---");
    for (i, client) in clients.iter().enumerate() {
        let stats = client.get_stats().await;
        println!("Client {}: {} sent, {} received, {}ms avg latency", 
                 i, stats.messages_sent, stats.messages_received, stats.average_latency_ms);
    }
    
    // Disconnect all clients
    println!("\n--- Cleanup ---");
    for (i, mut client) in clients.into_iter().enumerate() {
        match client.disconnect().await {
            Ok(_) => println!("✓ Client {} disconnected", i),
            Err(e) => println!("✗ Client {} disconnect failed: {}", i, e),
        }
    }
    
    // Stop server
    server_handle.abort();
    println!("✓ Server stopped");
    
    println!("\n🎉 Integration test completed successfully!");
    
    Ok(())
}