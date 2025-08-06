use rust_tcp_test::client::TcpClient;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let mut client = TcpClient::new();
    
    println!("Connecting to server...");
    client.connect("127.0.0.1:7777").await?;
    
    println!("Connected! Client ID: {}", client.client_id());
    
    // Test ping
    println!("Testing ping...");
    for i in 1..=5 {
        match client.ping().await {
            Ok(latency) => println!("Ping {}: {}ms", i, latency),
            Err(e) => println!("Ping {} failed: {}", i, e),
        }
        sleep(Duration::from_secs(1)).await;
    }
    
    // Test sending text messages
    println!("Sending text messages...");
    for i in 1..=3 {
        let message = format!("Hello from Rust client! Message #{}", i);
        client.send_text(message.clone()).await?;
        println!("Sent: {}", message);
        sleep(Duration::from_millis(500)).await;
    }
    
    // Test sending binary data
    println!("Sending binary data...");
    let binary_data = vec![0x48, 0x65, 0x6c, 0x6c, 0x6f]; // "Hello" in ASCII
    client.send_data(binary_data).await?;
    
    // Show final stats
    let stats = client.get_stats().await;
    println!("Final Stats:");
    println!("  Messages Sent: {}", stats.messages_sent);
    println!("  Messages Received: {}", stats.messages_received);
    println!("  Bytes Sent: {}", stats.bytes_sent);
    println!("  Bytes Received: {}", stats.bytes_received);
    println!("  Average Latency: {:.2}ms", stats.average_latency_ms);
    
    client.disconnect().await?;
    println!("Disconnected");
    
    Ok(())
}