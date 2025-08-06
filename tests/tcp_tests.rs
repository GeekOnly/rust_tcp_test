use rust_tcp_test::{client::TcpClient, server::TcpServer, message::*};
use tokio::time::{sleep, timeout, Duration};

#[tokio::test]
async fn test_client_server_connection() {
    let _ = env_logger::try_init();
    
    // Start server
    let server = TcpServer::new("127.0.0.1:8001".to_string());
    let server_task = tokio::spawn(async move {
        server.start().await
    });
    
    // Give server time to start
    sleep(Duration::from_millis(100)).await;
    
    // Connect client
    let mut client = TcpClient::new();
    assert!(client.connect("127.0.0.1:8001").await.is_ok());
    assert!(client.is_connected());
    
    // Test ping
    let latency = client.ping().await;
    assert!(latency.is_ok());
    assert!(latency.unwrap() < 1000); // Should be < 1 second for localhost
    
    // Cleanup
    client.disconnect().await.unwrap();
    server_task.abort();
}

#[tokio::test]
async fn test_message_serialization() {
    let msg = NetworkMessage::text_message(
        123,
        "test-client".to_string(),
        "Hello, World!".to_string()
    );
    
    // Test binary serialization
    let bytes = msg.to_bytes().unwrap();
    let deserialized = NetworkMessage::from_bytes(&bytes).unwrap();
    
    assert_eq!(msg.id, deserialized.id);
    assert_eq!(msg.client_id, deserialized.client_id);
    assert_eq!(msg.message_type, deserialized.message_type);
    
    // Test JSON serialization
    let json = msg.to_json().unwrap();
    assert!(json.contains("Hello, World!"));
    assert!(json.contains("test-client"));
}

#[tokio::test]
async fn test_client_stats() {
    let server = TcpServer::new("127.0.0.1:8002".to_string());
    let _server_task = tokio::spawn(async move {
        server.start().await
    });
    
    sleep(Duration::from_millis(100)).await;
    
    let mut client = TcpClient::new();
    client.connect("127.0.0.1:8002").await.unwrap();
    
    // Send some messages
    for i in 0..5 {
        client.send_text(format!("Message {}", i)).await.unwrap();
    }
    
    // Check stats
    let stats = client.get_stats().await;
    assert!(stats.messages_sent >= 5); // At least 5 + connect message
    assert!(stats.bytes_sent > 0);
    
    client.disconnect().await.unwrap();
}

#[tokio::test]
async fn test_multiple_clients() {
    let server = TcpServer::new("127.0.0.1:8003".to_string());
    let _server_task = tokio::spawn(async move {
        server.start().await
    });
    
    sleep(Duration::from_millis(100)).await;
    
    let mut clients = Vec::new();
    
    // Connect multiple clients
    for i in 0..3 {
        let mut client = TcpClient::with_client_id(format!("client-{}", i));
        client.connect("127.0.0.1:8003").await.unwrap();
        clients.push(client);
    }
    
    // All clients should be connected
    for client in &clients {
        assert!(client.is_connected());
    }
    
    // Test messaging between clients
    clients[0].send_text("Hello from client 0!".to_string()).await.unwrap();
    
    // Cleanup
    for mut client in clients {
        client.disconnect().await.unwrap();
    }
}

#[tokio::test]
async fn test_connection_timeout() {
    let mut client = TcpClient::new();
    
    // Try to connect to non-existent server
    let result = timeout(
        Duration::from_secs(2),
        client.connect("127.0.0.1:9999") // Hopefully nothing is running here
    ).await;
    
    // Should timeout or fail to connect
    assert!(result.is_err() || result.unwrap().is_err());
}

#[tokio::test]
async fn test_large_message() {
    let server = TcpServer::new("127.0.0.1:8004".to_string());
    let _server_task = tokio::spawn(async move {
        server.start().await
    });
    
    sleep(Duration::from_millis(100)).await;
    
    let mut client = TcpClient::new();
    client.connect("127.0.0.1:8004").await.unwrap();
    
    // Send large message (100KB)
    let large_data = vec![0x42; 100_000];
    let result = client.send_data(large_data).await;
    assert!(result.is_ok());
    
    client.disconnect().await.unwrap();
}