use crate::{
    Result,
    messages::{Request, Response},
};
use bincode::serde::{decode_from_slice, encode_to_vec};
use quinn::{ClientConfig, Connection, Endpoint};
use rustls::{
    DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{
        CryptoProvider, ring::default_provider, verify_tls12_signature, verify_tls13_signature,
    },
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use std::{net::SocketAddr, sync::Arc};
use tracing::debug;

pub struct Client {
    endpoint: Endpoint,
}

impl Client {
    /// Creates a new WebTransport client.
    ///
    /// # Errors
    /// Returns an error if the endpoint cannot be created.
    pub fn new() -> Result<Self> {
        let client_config = configure_client();
        let mut endpoint = Endpoint::client("0.0.0.0:0".parse()?)?;
        endpoint.set_default_client_config(client_config);

        Ok(Self { endpoint })
    }

    /// Connects to a WebTransport server.
    ///
    /// # Errors
    /// Returns an error if the connection cannot be established.
    pub async fn connect(&self, server_addr: SocketAddr) -> Result<Connection> {
        let connection = self.endpoint.connect(server_addr, "localhost")?.await?;

        debug!(server = %server_addr, "connected to server");
        Ok(connection)
    }

    /// Sends a message over a bidirectional stream and waits for a response.
    ///
    /// # Errors
    /// Returns an error if the stream cannot be opened or the message cannot be sent/received.
    pub async fn send_message(connection: &Connection, message: &[u8]) -> Result<Vec<u8>> {
        let (mut send, mut recv) = connection.open_bi().await?;

        send.write_all(message).await?;
        send.finish()?;

        let response = recv.read_to_end(1024 * 1024).await?;
        debug!(bytes = response.len(), "received response");

        Ok(response)
    }

    /// Sends a request and waits for a response.
    ///
    /// # Errors
    /// Returns an error if the request cannot be sent or response cannot be received.
    pub async fn send_request(
        connection: &Connection,
        request: impl Into<Request>,
    ) -> Result<Response> {
        let request: Request = request.into();
        let request_bytes = encode_to_vec(request, bincode::config::standard())?;
        let response_bytes = Self::send_message(connection, &request_bytes).await?;
        let (response, _) = decode_from_slice(&response_bytes, bincode::config::standard())?;
        Ok(response)
    }

    /// Sends a datagram.
    ///
    /// # Errors
    /// Returns an error if the datagram cannot be sent.
    pub fn send_datagram(connection: &Connection, data: &[u8]) -> Result<()> {
        connection.send_datagram(data.to_vec().into())?;
        debug!(bytes = data.len(), "sent datagram");
        Ok(())
    }

    pub fn local_addr(&self) -> Result<SocketAddr> {
        Ok(self.endpoint.local_addr()?)
    }
}

pub fn configure_client() -> ClientConfig {
    let crypto = rustls::ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(SkipServerVerification::new())
        .with_no_client_auth();

    let mut client_config = ClientConfig::new(Arc::new(
        quinn::crypto::rustls::QuicClientConfig::try_from(crypto).unwrap(),
    ));

    let mut transport_config = quinn::TransportConfig::default();
    transport_config.max_concurrent_bidi_streams(100_u8.into());
    transport_config.max_concurrent_uni_streams(100_u8.into());

    client_config.transport_config(Arc::new(transport_config));
    client_config
}

#[derive(Debug)]
struct SkipServerVerification(Arc<CryptoProvider>);

impl SkipServerVerification {
    fn new() -> Arc<Self> {
        Arc::new(Self(Arc::new(default_provider())))
    }
}

impl ServerCertVerifier for SkipServerVerification {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}
