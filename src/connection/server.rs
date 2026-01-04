use crate::{
    Result,
    messages::Request,
    node::{Node, Prepared, Ready},
};
use bincode::serde::{decode_from_slice, encode_to_vec};
use quinn::{Connection, Endpoint, RecvStream, SendStream, ServerConfig};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use std::{net::SocketAddr, sync::Arc};

pub struct Server {
    endpoint: Endpoint,
    rendezvous: Node<Ready>,
}

impl Server {
    /// Creates a new WebTransport server.
    ///
    /// # Errors
    /// Returns an error if the server cannot be created or bound to the address.
    pub fn new(addr: SocketAddr, node: Node<Prepared>) -> Result<Self> {
        let (server_config, _cert) = configure_server()?;
        let endpoint = Endpoint::server(server_config, addr)?;

        Ok(Self {
            endpoint,
            rendezvous: node.spawn(),
        })
    }

    pub fn spawn(self) -> tokio::task::JoinHandle<Result<()>> {
        tokio::spawn(async move { self.run().await })
    }

    /// Runs the server, accepting incoming connections.
    ///
    /// # Errors
    /// Returns an error if there's a problem with the server endpoint.
    async fn run(self) -> Result<()> {
        println!(
            "WebTransport server listening on {}",
            self.endpoint.local_addr()?
        );

        while let Some(incoming) = self.endpoint.accept().await {
            let rendezvous = self.rendezvous.clone();
            tokio::spawn(async move {
                match incoming.await {
                    Ok(connection) => {
                        if let Err(e) = handle_connection(connection, rendezvous).await {
                            eprintln!("Connection error: {e}");
                        }
                    }
                    Err(e) => {
                        eprintln!("Incoming connection error: {e}");
                    }
                }
            });
        }

        Ok(())
    }
}

async fn handle_connection(connection: Connection, handler: Node<Ready>) -> Result<()> {
    let remote_addr = connection.remote_address();
    println!("New connection from: {remote_addr}");

    loop {
        tokio::select! {
            stream = connection.accept_bi() => {
                match stream {
                    Ok((send, recv)) => {
                        let handler = handler.clone();
                        tokio::spawn(handle_bidirectional_stream(send, recv, handler));
                    }
                    Err(e) => {
                        println!("Connection closed: {e}");
                        break;
                    }
                }
            }
            dgram = connection.read_datagram() => {
                match dgram {
                    Ok(data) => {
                        println!("Received datagram: {} bytes", data.len());
                    }
                    Err(e) => {
                        println!("Datagram error: {e}");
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
) -> Result<()> {
    let data = recv.read_to_end(1024 * 1024).await?;
    println!("Received {} bytes on stream", data.len());

    // Try to deserialize as a Request
    let request = decode_from_slice::<Request, _>(&data, bincode::config::standard());
    let response = match request {
        Ok((request, _)) => node.handle_request(request).await,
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
