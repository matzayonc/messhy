use crate::{
    Error, Result,
    connection::client::configure_client,
    messages::Request,
    node::{Node, Prepared, Ready},
};
use bincode::serde::{decode_from_slice, encode_to_vec};
use quinn::{Connecting, Connection, Endpoint, Incoming, RecvStream, SendStream, ServerConfig};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use std::{net::SocketAddr, sync::Arc};
use tokio::sync::{mpsc, oneshot};
use tracing::{debug, error, info};

type ConnectionToOpen = (SocketAddr, String, oneshot::Sender<Result<Connecting>>);

pub struct Server {
    endpoint: Endpoint,
    node: Node<Ready>,
    requests: mpsc::Receiver<ConnectionToOpen>,
    handle: ServerHandle,
}

#[derive(Debug, Clone)]
pub struct ServerHandle(mpsc::Sender<ConnectionToOpen>);

impl ServerHandle {
    pub async fn connect(&self, address: SocketAddr, name: String) -> Result<Connection> {
        let (responder, receiver) = oneshot::channel();
        self.0.send((address, name, responder)).await?;
        let connecting = receiver.await??;
        let connection = connecting.await?;
        info!(remote = %connection.remote_address(), "connected to server");
        Ok(connection)
    }
}

impl Server {
    /// Creates a new WebTransport server.
    ///
    /// # Errors
    /// Returns an error if the server cannot be created or bound to the address.
    pub fn new(addr: SocketAddr, node: Node<Prepared>) -> Result<Self> {
        let (server_config, _cert) = configure_server()?;
        let endpoint = Endpoint::server(server_config, addr)?;

        let (sender, receiver) = mpsc::channel(32);
        let requests = receiver;
        let handle = ServerHandle(sender);

        Ok(Self {
            endpoint,
            node: node.spawn(),
            requests,
            handle,
        })
    }

    pub async fn spawn(self) -> tokio::task::JoinHandle<Result<()>> {
        let (sender, receiver) = oneshot::channel();
        let handle = tokio::spawn(async move {
            sender.send(()).expect("failed to send start signal");
            self.run().await
        });
        receiver.await.expect("failed to receive start signal");
        handle
    }

    /// Runs the server, accepting incoming connections.
    ///
    /// # Errors
    /// Returns an error if there's a problem with the server endpoint.
    async fn run(mut self) -> Result<()> {
        info!(addr = %self.endpoint.local_addr()?, "server listening");

        loop {
            tokio::select! {
                Some(incoming) = self.endpoint.accept() => {
                    self.handle_incoming_connection(incoming);
                }
                Some(endpoint) = self.requests.recv() => {
                    self.open_connection(endpoint).await;
                }
                else => break,
            }
        }

        Ok(())
    }

    async fn open_connection(&self, endpoint: ConnectionToOpen) {
        let (addr, host, responder) = endpoint;
        let connection = self
            .endpoint
            .connect_with(configure_client(), addr, &host)
            .map_err(Error::from);
        responder.send(connection).unwrap();
    }

    fn handle_incoming_connection(&self, incoming: Incoming) {
        let rendezvous = self.node.clone();
        tokio::spawn(async move {
            match incoming.await {
                Ok(connection) => {
                    if let Err(e) = handle_connection(connection, rendezvous).await {
                        error!(error = %e, "connection error");
                    }
                }
                Err(e) => {
                    error!(error = %e, "incoming connection error");
                }
            }
        });
    }

    pub fn handle(&self) -> ServerHandle {
        self.handle.clone()
    }
}

async fn handle_connection(connection: Connection, handler: Node<Ready>) -> Result<()> {
    let remote_addr = connection.remote_address();
    info!(remote = %remote_addr, "new connection");

    loop {
        tokio::select! {
            stream = connection.accept_bi() => {
                match stream {
                    Ok((send, recv)) => {
                        let handler = handler.clone();
                        tokio::spawn(handle_bidirectional_stream(send, recv, handler, remote_addr));
                    }
                    Err(e) => {
                        debug!(error = %e, "connection closed");
                        break;
                    }
                }
            }
            dgram = connection.read_datagram() => {
                match dgram {
                    Ok(data) => {
                        debug!(bytes = data.len(), "received datagram");
                    }
                    Err(e) => {
                        debug!(error = %e, "datagram error");
                    }
                }
            }
        }
    }

    Ok(())
}

async fn handle_bidirectional_stream(
    mut send: SendStream,
    mut recv: RecvStream,
    node: Node<Ready>,
    remote_addr: SocketAddr,
) -> Result<()> {
    let data = recv.read_to_end(1024 * 1024).await?;
    debug!(bytes = data.len(), "received stream data");

    // Try to deserialize as a Request
    let request = decode_from_slice::<Request, _>(&data, bincode::config::standard());
    let response = match request {
        Ok((request, _)) => node.handle_request(request, remote_addr).await,
        Err(_) => {
            // Fallback to echo for raw bytes
            let response = format!("Echo: received {} bytes", data.len());
            send.write_all(response.as_bytes()).await?;
            send.finish()?;
            return Ok(());
        }
    };

    let response_bytes = encode_to_vec(&response, bincode::config::standard())?;
    send.write_all(&response_bytes).await?;
    send.finish()?;

    Ok(())
}

fn configure_server() -> Result<(ServerConfig, Vec<u8>)> {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()])?;
    let cert_der = cert.cert.der().to_vec();
    let priv_key = PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der());

    let mut server_config = ServerConfig::with_single_cert(
        vec![CertificateDer::from(cert_der.clone())],
        priv_key.into(),
    )?;

    let transport_config = Arc::get_mut(&mut server_config.transport).unwrap();
    transport_config.max_concurrent_bidi_streams(100_u8.into());
    transport_config.max_concurrent_uni_streams(100_u8.into());

    Ok((server_config, cert_der))
}
