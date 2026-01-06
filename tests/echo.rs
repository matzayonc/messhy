use messhy::{
    connection::{client::Client, server::Server},
    messages::Response,
    node::Node,
    service::echo::{EchoRequest, EchoResponse},
};

use crate::common::init;

mod common;

#[tokio::test]
async fn test_echo_service() {
    init();
    let address = "127.0.0.1:8080".parse().unwrap();

    let node = Node::new();
    Server::new(address, node).unwrap().spawn().await;

    let client = Client::new().unwrap();
    let connection = client.connect(address).await.unwrap();

    let request = EchoRequest(42);
    let response = Client::send_request(&connection, request).await.unwrap();

    assert_eq!(response, Response::Echo(EchoResponse(42)));
}
