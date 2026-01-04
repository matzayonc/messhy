use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RendezvousRequest {
    Register { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RendezvousResponse {
    Registered { id: u64 },
}

#[derive(Debug, Clone)]
struct Registration {
    #[allow(dead_code)]
    id: u64,
    #[allow(dead_code)]
    name: String,
}

#[derive(Debug, Clone)]
pub struct RendezvousService {
    registrations: Arc<Mutex<HashMap<u64, Registration>>>,
    next_id: Arc<Mutex<u64>>,
}

impl Default for RendezvousService {
    fn default() -> Self {
        Self::new()
    }
}

impl RendezvousService {
    #[must_use]
    pub fn new() -> Self {
        Self {
            registrations: Arc::new(Mutex::new(HashMap::new())),
            next_id: Arc::new(Mutex::new(1)),
        }
    }

    /// Handle a rendezvous request and return the appropriate response.
    ///
    /// # Panics
    /// Panics if the internal mutex is poisoned.
    #[must_use]
    pub fn handle_request(&self, request: RendezvousRequest) -> RendezvousResponse {
        match request {
            RendezvousRequest::Register { name } => {
                let mut next_id = self.next_id.lock().unwrap();
                let id = *next_id;
                *next_id += 1;
                drop(next_id);

                let registration = Registration {
                    id,
                    name: name.clone(),
                };

                self.registrations.lock().unwrap().insert(id, registration);

                println!("Rendezvous Register request for: {name} with ID: {id}");
                RendezvousResponse::Registered { id }
            }
        }
    }

    /// Get the number of registered clients.
    ///
    /// # Panics
    /// Panics if the internal mutex is poisoned.
    #[must_use]
    pub fn registration_count(&self) -> usize {
        self.registrations.lock().unwrap().len()
    }
}
