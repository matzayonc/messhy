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
