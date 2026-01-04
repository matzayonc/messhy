use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RendezvousRequest {
    Register { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RendezvousResponse {
    Registered { id: u64 },
}

#[derive(Debug, Clone)]
struct Registration {}

pub struct RendezvousActor {
    registrations: HashMap<u64, Registration>,
    next_id: u64,
}

impl Default for RendezvousActor {
    fn default() -> Self {
        Self::new()
    }
}

impl RendezvousActor {
    pub fn new() -> Self {
        Self {
            registrations: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn handle_request(&mut self, request: RendezvousRequest) -> RendezvousResponse {
        match request {
            RendezvousRequest::Register { name } => {
                let id = self.next_id;
                self.next_id += 1;

                let registration = Registration {};

                self.registrations.insert(id, registration);

                println!("Rendezvous Register request for: {name} with ID: {id}");
                RendezvousResponse::Registered { id }
            }
        }
    }
}
