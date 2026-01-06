use messhy::{
    connection::{client::Client, server::Server},
    node::Node,
};
use std::time::Duration;
use tokio::time::sleep;

use crate::common::init;

mod common;

#[tokio::test]
async fn test_server_client_communication() {
    init();
    let addr = "127.0.0.1:14433".parse().unwrap();

    let node = Node::new();
    Server::new(addr, node).unwrap().spawn().await;

    let client = Client::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let message = b"Hello from test!";
    let response = Client::send_message(&connection, message).await.unwrap();

    let response_str = String::from_utf8_lossy(&response);
    assert!(response_str.contains("received"));
    assert!(response_str.contains(&message.len().to_string()));

    println!("✓ Bidirectional stream test passed");
}

#[tokio::test]
async fn test_datagram_send() {
    init();
    let addr = "127.0.0.1:14434".parse().unwrap();

    let node = Node::new();
    let _ = Server::new(addr, node).unwrap().spawn().await;

    let client = Client::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let result = Client::send_datagram(&connection, b"Test datagram");
    assert!(result.is_ok());

    sleep(Duration::from_millis(100)).await;

    println!("✓ Datagram test passed");
}

#[tokio::test]
async fn test_multiple_messages() {
    init();
    let addr = "127.0.0.1:14435".parse().unwrap();

    let node = Node::new();
    let _ = Server::new(addr, node).unwrap().spawn().await;

    let client = Client::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    for i in 0..5 {
        let message = format!("Message {i}");
        let response = Client::send_message(&connection, message.as_bytes())
            .await
            .unwrap();
        assert!(!response.is_empty());
    }

    println!("✓ Multiple messages test passed");
}
