use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rust_tcp_test::{client::TcpClient, server::TcpServer, message::NetworkMessage};
use tokio::runtime::Runtime;

fn benchmark_message_serialization(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    
    c.bench_function("message_serialization", |b| {
        b.iter(|| {
            let msg = NetworkMessage::text_message(
                black_box(123),
                black_box("test-client".to_string()),
                black_box("Hello, World!".to_string())
            );
            
            let bytes = msg.to_bytes().unwrap();
            let _deserialized = NetworkMessage::from_bytes(&bytes).unwrap();
        });
    });
}

fn benchmark_client_server_throughput(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    
    c.bench_function("client_server_throughput", |b| {
        b.to_async(&rt).iter(|| async {
            let server = TcpServer::new("127.0.0.1:9001".to_string());
            let _server_task = tokio::spawn(async move {
                server.start().await
            });
            
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            
            let mut client = TcpClient::new();
            client.connect("127.0.0.1:9001").await.unwrap();
            
            // Send 100 messages
            for i in 0..100 {
                client.send_text(format!("Message {}", i)).await.unwrap();
            }
            
            client.disconnect().await.unwrap();
        });
    });
}

criterion_group!(benches, benchmark_message_serialization, benchmark_client_server_throughput);
criterion_main!(benches);