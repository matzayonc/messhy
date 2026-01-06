use serde::{Deserialize, Serialize};
use std::{collections::HashMap, net::SocketAddr};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RendezvousRequest {
    Register { name: String },
    RetrieveAll,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RendezvousResponse {
    Registered { id: u64 },
    AllRegistrations(Vec<Registration>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registration {
    pub ip_address: SocketAddr,
}

pub struct RendezvousService {
    registrations: HashMap<u64, Registration>,
    next_id: u64,
}

impl Default for RendezvousService {
    fn default() -> Self {
        Self::new()
    }
}

impl RendezvousService {
    pub fn new() -> Self {
        Self {
            registrations: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn handle_request(
        &mut self,
        request: RendezvousRequest,
        ip_address: SocketAddr,
    ) -> RendezvousResponse {
        match request {
            RendezvousRequest::Register { name } => {
                let id = self.next_id;
                self.next_id += 1;

                let registration = Registration { ip_address };

                self.registrations.insert(id, registration);

                info!(name = %name, id = %id, ip = %ip_address, "registered client");
                RendezvousResponse::Registered { id }
            }
            RendezvousRequest::RetrieveAll => {
                let registrations = self
                    .registrations
                    .values()
                    .cloned()
                    .collect::<Vec<Registration>>();

                info!(count = registrations.len(), "retrieved all registrations");
                RendezvousResponse::AllRegistrations(registrations)
            }
        }
    }
}
