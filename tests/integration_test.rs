use messhy::{
    connection::{client::Client, server::Server},
    messages::{Request, Response},
    node::Node,
    service::rendezvous::{RendezvousRequest, RendezvousResponse},
};
use std::time::Duration;
use tokio::time::sleep;

use crate::common::init_crypto;

mod common;

#[tokio::test]
async fn test_server_client_communication() {
    init_crypto();
    let addr = "127.0.0.1:14433".parse().unwrap();

    let node = Node::new();
    Server::new(addr, node).unwrap().spawn();

    sleep(Duration::from_millis(100)).await;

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
async fn test_register_request() {
    init_crypto();
    let addr = "127.0.0.1:14436".parse().unwrap();

    let node = Node::new();
    Server::new(addr, node).unwrap().spawn();

    sleep(Duration::from_millis(100)).await;

    let client = Client::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let request = Request::Rendezvous(RendezvousRequest::Register {
        name: "TestUser".to_string(),
    });
    let response = Client::send_request(&connection, &request).await.unwrap();

    match response {
        Response::Rendezvous(RendezvousResponse::Registered { id }) => {
            assert!(id > 0);
            println!("✓ Register request test passed with ID: {id}");
        }
        Response::Error { message } => {
            panic!("Unexpected error response: {message}");
        }
        _ => {
            panic!("Unexpected response variant");
        }
    }
}

#[tokio::test]
async fn test_datagram_send() {
    init_crypto();
    let addr = "127.0.0.1:14434".parse().unwrap();

    let node = Node::new();
    Server::new(addr, node).unwrap().spawn();

    sleep(Duration::from_millis(100)).await;

    let client = Client::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let result = Client::send_datagram(&connection, b"Test datagram");
    assert!(result.is_ok());

    sleep(Duration::from_millis(100)).await;

    println!("✓ Datagram test passed");
}

#[tokio::test]
async fn test_multiple_messages() {
    init_crypto();
    let addr = "127.0.0.1:14435".parse().unwrap();

    let node = Node::new();
    Server::new(addr, node).unwrap().spawn();

    sleep(Duration::from_millis(100)).await;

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
