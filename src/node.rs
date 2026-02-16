use std::net::SocketAddr;

use tokio::sync::{mpsc, oneshot};

use crate::{
    messages::{Request, Response},
    service::{
        echo::{EchoRequest, EchoResponse, EchoService},
        rendezvous::{
            RendezvousRequest, RendezvousResponse, RendezvousService, RequestMeta, Service,
        },
    },
};

pub struct Prepared {
    rendezvous: RendezvousService,
    echo: EchoService,
}

#[derive(Clone)]
pub struct Ready {
    rendezvous: mpsc::Sender<(
        RendezvousRequest,
        SocketAddr,
        oneshot::Sender<RendezvousResponse>,
    )>,
    echo: mpsc::Sender<(EchoRequest, oneshot::Sender<EchoResponse>)>,
}

#[derive(Debug)]
pub struct Node<S>(S);

impl Clone for Node<Ready> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Default for Node<Prepared> {
    fn default() -> Self {
        Self::new()
    }
}

impl Node<Prepared> {
    #[must_use]
    pub fn new() -> Self {
        let rendezvous = RendezvousService::new();
        let echo = EchoService::new();

        Self(Prepared { rendezvous, echo })
    }

    pub fn spawn(self) -> Node<Ready> {
        let Self(Prepared {
            mut rendezvous,
            mut echo,
        }) = self;

        let rendezvous = spawn_with_addr(
            move |message: RendezvousRequest, ip_address: SocketAddr| -> RendezvousResponse {
                let meta = RequestMeta { ip_address };
                rendezvous.handle_request(message, meta)
            },
        );

        let echo =
            spawn(move |message: EchoRequest| -> EchoResponse { echo.handle_request(message) });

        Node(Ready { rendezvous, echo })
    }
}

impl Node<Ready> {
    pub async fn handle_request(&self, request: Request, remote_addr: SocketAddr) -> Response {
        match request {
            Request::Rendezvous(request) => {
                let (send, recv) = oneshot::channel();
                let _ = self.0.rendezvous.send((request, remote_addr, send)).await;
                let response = recv.await.expect("Actor task has been killed");
                Response::Rendezvous(response)
            }
            Request::Echo(request) => {
                let (send, recv) = oneshot::channel();
                let _ = self.0.echo.send((request, send)).await;
                let response = recv.await.expect("Actor task has been killed");
                Response::Echo(response)
            }
        }
    }
}

fn spawn<M, R, H>(mut h: H) -> mpsc::Sender<(M, oneshot::Sender<R>)>
where
    H: FnMut(M) -> R + Send + 'static,
    M: Send + 'static,
    R: Send + 'static,
{
    let (sender, mut receiver) = mpsc::channel::<(M, oneshot::Sender<R>)>(32);

    tokio::spawn(async move {
        while let Some((message, respond_to)) = receiver.recv().await {
            let response = h(message);
            let _ = respond_to.send(response);
        }
    });

    sender
}

fn spawn_with_addr<M, R, H>(mut h: H) -> mpsc::Sender<(M, SocketAddr, oneshot::Sender<R>)>
where
    H: FnMut(M, SocketAddr) -> R + Send + 'static,
    M: Send + 'static,
    R: Send + 'static,
{
    let (sender, mut receiver) = mpsc::channel::<(M, SocketAddr, oneshot::Sender<R>)>(32);

    tokio::spawn(async move {
        while let Some((message, addr, respond_to)) = receiver.recv().await {
            let response = h(message, addr);
            let _ = respond_to.send(response);
        }
    });

    sender
}
