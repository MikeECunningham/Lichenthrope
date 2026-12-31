// SPDX-License-Identifier: Apache-2.0
//! Direct play has no account authority. Bind the address to a session
//! certificate after the first completed TLS handshake. A changed key during
//! the same session fails closed, including a change between browse and join.
//! This is first-contact trust, not proof of a person's real-world identity.
use quinn::{
    ClientConfig, Connection, ServerConfig, TransportConfig,
    crypto::rustls::{QuicClientConfig, QuicServerConfig},
};
use rustls::{
    DigitallySignedStruct, Error, RootCertStore, SignatureScheme,
    client::{
        WebPkiServerVerifier,
        danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    },
    crypto::{self, WebPkiSupportedAlgorithms},
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
};
use std::{
    collections::HashMap,
    io,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

pub(super) const SERVER_NAME: &str = "lobby.lichenthrope.invalid";
// Revision two opens a dedicated ordered stream for each played match.
// A revision-one lobby would never accept that stream and would hang at Start.
const ALPN: &[u8] = b"lichenthrope-lobby/2";

// Quinn and rcgen use the same ring backend. Keep provider choice explicit
// even in a workspace that enables another provider for an unrelated client.
#[allow(
    deprecated,
    reason = "the selected Quinn backend uses ring for TLS 1.3"
)]
fn provider() -> Arc<crypto::CryptoProvider> {
    Arc::new(crypto::ring::default_provider())
}
fn settings() -> Arc<TransportConfig> {
    let mut transport = TransportConfig::default();
    transport
        .keep_alive_interval(Some(Duration::from_secs(3)))
        .max_idle_timeout(Some(Duration::from_secs(30).try_into().unwrap()))
        // Keep room for a rematch while the previous stream is finishing.
        .max_concurrent_bidi_streams(2u32.into())
        .max_concurrent_uni_streams(1u32.into())
        .send_window(8 << 20)
        .receive_window((8u32 << 20).into())
        .stream_receive_window((4u32 << 20).into())
        .datagram_send_buffer_size(super::session::DATAGRAM_BUDGET)
        .datagram_receive_buffer_size(Some(256 << 10));
    Arc::new(transport)
}

pub(super) struct Host(ServerConfig);
impl Host {
    pub(super) fn new() -> io::Result<Self> {
        let keys = rcgen::generate_simple_self_signed([SERVER_NAME.to_owned()])
            .map_err(io::Error::other)?;
        let mut tls = rustls::ServerConfig::builder_with_provider(provider())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(io::Error::other)?
            .with_no_client_auth()
            .with_single_cert(
                vec![keys.cert.into()],
                PrivatePkcs8KeyDer::from(keys.signing_key.serialize_der()).into(),
            )
            .map_err(io::Error::other)?;
        tls.alpn_protocols = vec![ALPN.to_owned()];
        let crypto = QuicServerConfig::try_from(tls).map_err(io::Error::other)?;
        let mut server = ServerConfig::with_crypto(Arc::new(crypto));
        server.transport_config(settings());
        Ok(Self(server))
    }
    pub(super) fn config(&self) -> ServerConfig {
        self.0.clone()
    }
}

#[derive(Clone, Default)]
pub(super) struct Trust(Arc<Mutex<HashMap<SocketAddr, CertificateDer<'static>>>>);
impl Trust {
    pub(super) fn client(&self, addr: SocketAddr) -> io::Result<ClientConfig> {
        let builder = rustls::ClientConfig::builder_with_provider(provider())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(io::Error::other)?;
        let algorithms = builder.crypto_provider().signature_verification_algorithms;
        let known = self.0.lock().unwrap().get(&addr).cloned();
        let mut tls = if let Some(cert) = known {
            let mut roots = RootCertStore::empty();
            roots.add(cert).map_err(io::Error::other)?;
            builder.with_root_certificates(roots)
        } else {
            builder
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(FirstUse(algorithms)))
        }
        .with_no_client_auth();
        tls.alpn_protocols = vec![ALPN.to_owned()];
        let mut client = ClientConfig::new(Arc::new(
            QuicClientConfig::try_from(tls).map_err(io::Error::other)?,
        ));
        client.transport_config(settings());
        Ok(client)
    }

    pub(super) fn remember(&self, addr: SocketAddr, conn: &Connection) -> io::Result<()> {
        let identity = conn
            .peer_identity()
            .and_then(|p| p.downcast::<Vec<CertificateDer<'static>>>().ok())
            .and_then(|v| v.first().cloned())
            .ok_or(io::ErrorKind::PermissionDenied)?;
        let mut hosts = self.0.lock().unwrap();
        if hosts.get(&addr).is_some_and(|known| *known != identity) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "server identity changed during the session",
            ));
        }
        hosts.insert(addr, identity);
        Ok(())
    }
}

#[derive(Debug)]
struct FirstUse(WebPkiSupportedAlgorithms);
impl ServerCertVerifier for FirstUse {
    fn verify_server_cert(
        &self,
        end: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        if !chain.is_empty() || end.len() > 4096 {
            return Err(Error::General("expected a direct host certificate".into()));
        }
        // Trust only this individual host for the first connection. WebPKI
        // checks the host name, validity, key use and certificate signatures.
        let mut roots = RootCertStore::empty();
        roots.add(end.clone().into_owned())?;
        let verifier = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider())
            .build()
            .map_err(|e| Error::General(e.to_string()))?;
        verifier.verify_server_cert(end, chain, name, ocsp, now)
    }
    fn verify_tls12_signature(
        &self,
        bytes: &[u8],
        cert: &CertificateDer<'_>,
        sig: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        crypto::verify_tls12_signature(bytes, cert, sig, &self.0)
    }
    fn verify_tls13_signature(
        &self,
        bytes: &[u8],
        cert: &CertificateDer<'_>,
        sig: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        crypto::verify_tls13_signature(bytes, cert, sig, &self.0)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.supported_schemes()
    }
}
