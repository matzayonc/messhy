use serde::{Deserialize, Serialize};

use crate::service::rendezvous::{RendezvousRequest, RendezvousResponse};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Request {
    Rendezvous(RendezvousRequest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Response {
    Rendezvous(RendezvousResponse),
    Error { message: String },
}
