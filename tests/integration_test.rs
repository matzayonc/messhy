use messhy::{
    connection::{client::WebTransportClient, server::WebTransportServer},
    messages::{Request, Response},
    node::Node,
    service::rendezvous::{self, RendezvousResponse},
};
use std::time::Duration;
use tokio::time::sleep;

fn init_crypto() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
}

#[tokio::test]
async fn test_server_client_communication() {
    init_crypto();
    let addr = "127.0.0.1:14433".parse().unwrap();

    let node = Node::new();
    let server = WebTransportServer::new(addr, node).unwrap();

    tokio::spawn(async move {
        server.run().await.unwrap();
    });

    sleep(Duration::from_millis(100)).await;

    let client = WebTransportClient::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let message = b"Hello from test!";
    let response = WebTransportClient::send_message(&connection, message)
        .await
        .unwrap();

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
    let server = WebTransportServer::new(addr, node).unwrap();

    tokio::spawn(async move {
        server.run().await.unwrap();
    });

    sleep(Duration::from_millis(100)).await;

    let client = WebTransportClient::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let request = Request::Rendezvous(rendezvous::RendezvousRequest::Register {
        name: "TestUser".to_string(),
    });
    let response = WebTransportClient::send_request(&connection, &request)
        .await
        .unwrap();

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
    let server = WebTransportServer::new(addr, node).unwrap();

    tokio::spawn(async move {
        server.run().await.unwrap();
    });

    sleep(Duration::from_millis(100)).await;

    let client = WebTransportClient::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let result = WebTransportClient::send_datagram(&connection, b"Test datagram");
    assert!(result.is_ok());

    sleep(Duration::from_millis(100)).await;

    println!("✓ Datagram test passed");
}

#[tokio::test]
async fn test_multiple_messages() {
    init_crypto();
    let addr = "127.0.0.1:14435".parse().unwrap();

    let node = Node::new();
    let server = WebTransportServer::new(addr, node).unwrap();

    tokio::spawn(async move {
        server.run().await.unwrap();
    });

    sleep(Duration::from_millis(100)).await;

    let client = WebTransportClient::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    for i in 0..5 {
        let message = format!("Message {i}");
        let response = WebTransportClient::send_message(&connection, message.as_bytes())
            .await
            .unwrap();
        assert!(!response.is_empty());
    }

    println!("✓ Multiple messages test passed");
}
