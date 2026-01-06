use messhy::{
    connection::{client::Client, server::Server},
    messages::Response,
    node::Node,
    service::{
        echo::{EchoRequest, EchoResponse},
        rendezvous::{self, Registration, RendezvousRequest, RendezvousResponse},
    },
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
    init();
    let rendezvous_server = "127.0.0.1:14437".parse().unwrap();
    {
        Server::new(rendezvous_server, Node::new())
            .unwrap()
            .spawn()
            .await;
    }

    let alice_client = {
        let alice = "127.0.0.1:14438".parse().unwrap();
        let server = Server::new(alice, Node::new()).unwrap();
        let handle = server.handle();
        server.spawn().await;
        handle
    };

    {
        let bob = Server::new("127.0.0.1:14439".parse().unwrap(), Node::new()).unwrap();
        let handle = bob.handle();
        bob.spawn().await;
        let randevous_connection = handle
            .connect(rendezvous_server, "localhost".to_string())
            .await
            .unwrap();

        let request = RendezvousRequest::Register {
            name: "Bob".to_string(),
        };
        let response = Client::send_request(&randevous_connection, request)
            .await
            .unwrap();
        assert_eq!(
            response,
            Response::Rendezvous(RendezvousResponse::Registered { id: 1 })
        );
    }

    let rendezvous_connection = alice_client
        .connect(rendezvous_server, "localhost".to_string())
        .await
        .unwrap();

    let request = RendezvousRequest::RetrieveAll;
    let response = Client::send_request(&rendezvous_connection, request)
        .await
        .unwrap();

    assert_eq!(
        response,
        Response::Rendezvous(RendezvousResponse::AllRegistrations(vec![Registration {
            ip_address: "127.0.0.1:14439".parse().unwrap(),
        }]))
    );

    let registrations = match response {
        Response::Rendezvous(RendezvousResponse::AllRegistrations(registrations)) => registrations,
        _ => panic!("Unexpected response"),
    };
    let bobs_registration = &registrations.get(0).unwrap();
    let connection = alice_client
        .connect(bobs_registration.ip_address, "Bob".to_string())
        .await
        .unwrap();
    let bobs_response = Client::send_request(&connection, EchoRequest(42))
        .await
        .unwrap();

    assert_eq!(bobs_response, Response::Echo(EchoResponse(42)));
}
