use crate::Result;
use quinn::{Connection, Endpoint, RecvStream, SendStream, ServerConfig};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use std::{net::SocketAddr, sync::Arc};

pub struct WebTransportServer {
    endpoint: Endpoint,
}

impl WebTransportServer {
    /// Creates a new WebTransport server.
    ///
    /// # Errors
    /// Returns an error if the server cannot be created or bound to the address.
    pub fn new(addr: SocketAddr) -> Result<Self> {
        let (server_config, _cert) = configure_server()?;
        let endpoint = Endpoint::server(server_config, addr)?;

        Ok(Self { endpoint })
    }

    /// Runs the server, accepting incoming connections.
    ///
    /// # Errors
    /// Returns an error if there's a problem with the server endpoint.
    pub async fn run(self) -> Result<()> {
        println!(
            "WebTransport server listening on {}",
            self.endpoint.local_addr()?
        );

        while let Some(incoming) = self.endpoint.accept().await {
            tokio::spawn(async move {
                match incoming.await {
                    Ok(connection) => {
                        if let Err(e) = handle_connection(connection).await {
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

async fn handle_connection(connection: Connection) -> Result<()> {
    let remote_addr = connection.remote_address();
    println!("New connection from: {remote_addr}");

    loop {
        tokio::select! {
            stream = connection.accept_bi() => {
                match stream {
                    Ok((send, recv)) => {
                        tokio::spawn(handle_bidirectional_stream(send, recv));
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

async fn handle_bidirectional_stream(mut send: SendStream, mut recv: RecvStream) -> Result<()> {
    let data = recv.read_to_end(1024 * 1024).await?;
    println!("Received {} bytes on stream", data.len());

    let response = format!("Echo: received {} bytes", data.len());
    send.write_all(response.as_bytes()).await?;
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
