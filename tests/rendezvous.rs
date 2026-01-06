use messhy::{
    connection::{client::Client, server::Server},
    messages::Response,
    node::Node,
    service::rendezvous::{Registration, RendezvousRequest, RendezvousResponse},
};

use crate::common::init;

mod common;

#[tokio::test]
async fn test_register_request() {
    init();
    let addr = "127.0.0.1:14436".parse().unwrap();

    let node = Node::new();
    Server::new(addr, node).unwrap().spawn().await;

    let client = Client::new().unwrap();
    let connection = client.connect(addr).await.unwrap();

    let request = RendezvousRequest::Register {
        name: "TestUser".to_string(),
    };
    let response = Client::send_request(&connection, request).await.unwrap();
    assert_eq!(
        response,
        Response::Rendezvous(RendezvousResponse::Registered { id: 1 })
    );

    let request = RendezvousRequest::RetrieveAll;
    let response = Client::send_request(&connection, request).await.unwrap();

    let expected_addr = format!("127.0.0.1:{}", client.local_addr().unwrap().port())
        .parse()
        .unwrap();

    assert_eq!(
        response,
        Response::Rendezvous(RendezvousResponse::AllRegistrations(vec![Registration {
            ip_address: expected_addr,
        }]))
    );
}

#[tokio::test]
async fn test_retrieve_empty() {
    let main_server_addr = "127.0.0.1:14437".parse().unwrap();

    Server::new(main_server_addr, Node::new())
        .unwrap()
        .spawn()
        .await;

    let client = Client::new().unwrap();
    let connection = client.connect(main_server_addr).await.unwrap();

    let request = RendezvousRequest::RetrieveAll;
    let response = Client::send_request(&connection, request).await.unwrap();

    assert_eq!(
        response,
        Response::Rendezvous(RendezvousResponse::AllRegistrations(Vec::new()))
    );
}
