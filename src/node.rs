use tokio::sync::{mpsc, oneshot};

use crate::{
    messages::{Request, Response},
    service::rendezvous::{RendezvousActor, RendezvousRequest, RendezvousResponse},
};

pub struct Prepared {
    rendezvous: RendezvousActor,
}

#[derive(Clone)]
pub struct Ready {
    rendezvous: mpsc::Sender<(RendezvousRequest, oneshot::Sender<RendezvousResponse>)>,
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
        let rendezvous = RendezvousActor::new();
        Self(Prepared { rendezvous })
    }

    pub fn spawn(self) -> Node<Ready> {
        let mut actor = self.0.rendezvous;

        let sender = spawn(move |message: RendezvousRequest| -> RendezvousResponse {
            actor.handle_request(message)
        });

        Node(Ready { rendezvous: sender })
    }
}

impl Node<Ready> {
    pub async fn handle_request(&self, request: Request) -> Response {
        match request {
            Request::Rendezvous(request) => {
                let (send, recv) = oneshot::channel();
                let _ = self.0.rendezvous.send((request, send)).await;
                let response = recv.await.expect("Actor task has been killed");
                Response::Rendezvous(response)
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
