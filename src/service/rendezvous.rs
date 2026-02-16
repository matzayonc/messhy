use serde::{Deserialize, Serialize};
use std::{collections::HashMap, net::SocketAddr};
use tracing::info;
use crate::service;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registration {
    pub ip_address: SocketAddr,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestMeta {
    pub ip_address: SocketAddr,
}

pub trait Service {
    type Request;
    type Response;

    fn handle_request(&mut self, request: Self::Request, meta: RequestMeta) -> Self::Response;
}

// Use the #[service] macro to generate RendezvousRequest, RendezvousResponse,
// and the trait definition
#[service]
trait Rendezvous {
    fn register(name: String) -> u64;
    fn retrieve_all() -> Vec<Registration>;
}

// The actual service implementation with state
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
}

// Implement the Rendezvous trait methods
impl Rendezvous for RendezvousService {
    fn register(&mut self, name: String, meta: RequestMeta) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let registration = Registration {
            ip_address: meta.ip_address,
        };

        self.registrations.insert(id, registration);

        info!(name = %name, id = %id, ip = %meta.ip_address, "registered client");
        id
    }

    fn retrieve_all(&mut self, _meta: RequestMeta) -> Vec<Registration> {
        let registrations = self
            .registrations
            .values()
            .cloned()
            .collect::<Vec<Registration>>();

        info!(count = registrations.len(), "retrieved all registrations");
        registrations
    }
}
