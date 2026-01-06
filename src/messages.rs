use serde::{Deserialize, Serialize};

use crate::service::{
    echo::{EchoRequest, EchoResponse},
    rendezvous::{RendezvousRequest, RendezvousResponse},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Request {
    Rendezvous(RendezvousRequest),
    Echo(EchoRequest),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Response {
    Rendezvous(RendezvousResponse),
    Echo(EchoResponse),
    Error { message: String },
}

impl From<RendezvousRequest> for Request {
    fn from(req: RendezvousRequest) -> Self {
        Request::Rendezvous(req)
    }
}

impl From<EchoRequest> for Request {
    fn from(req: EchoRequest) -> Self {
        Request::Echo(req)
    }
}
