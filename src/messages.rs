use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Request {
    Rendezvous(crate::services::rendezvous::RendezvousRequest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Response {
    Rendezvous(crate::services::rendezvous::RendezvousResponse),
    Error { message: String },
}
