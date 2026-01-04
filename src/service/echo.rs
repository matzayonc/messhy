use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct EchoService;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EchoRequest(pub u64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EchoResponse(pub u64);

impl Default for EchoService {
    fn default() -> Self {
        Self::new()
    }
}

impl EchoService {
    pub fn new() -> Self {
        Self
    }

    pub fn handle_request(&mut self, request: EchoRequest) -> EchoResponse {
        EchoResponse(request.0)
    }
}
