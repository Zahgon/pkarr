
use std::{fmt::Debug, sync::Arc};

use ed25519_dalek::pkcs8::{Document, EncodePrivateKey, EncodePublicKey};
use futures_lite::{pin, stream::block_on};
use rustls::{
    client::danger::{DangerousClientConfigBuilder, ServerCertVerified, ServerCertVerifier},
    crypto::ring::sign::any_eddsa_type,
    crypto::{verify_tls13_signature_with_raw_key, WebPkiSupportedAlgorithms},
    pki_types::CertificateDer,
    pki_types::SubjectPublicKeyInfoDer,
    server::AlwaysResolvesServerRawPublicKeys,
    sign::CertifiedKey,
    CertificateError, ServerConfig, SignatureScheme,
};

use crate::{Client, Keypair, PublicKey};

#[derive(Debug)]
pub struct CertVerifier(Client);

static SUPPORTED_ALGORITHMS: WebPkiSupportedAlgorithms = WebPkiSupportedAlgorithms {
    all: &[webpki::ring::ED25519],
    mapping: &[(SignatureScheme::ED25519, &[webpki::ring::ED25519])],
};

impl ServerCertVerifier for CertVerifier {
    
    fn verify_server_cert(
        &self,
        endpoint_certificate: &rustls::pki_types::CertificateDer<'_>,
        intermediates: &[rustls::pki_types::CertificateDer<'_>],
        host_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> { panic!("STUB: not implemented") }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> { panic!("STUB: not implemented") }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> { panic!("STUB: not implemented") }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> { panic!("STUB: not implemented") }

    fn requires_raw_public_keys(&self) -> bool { panic!("STUB: not implemented") }
}

impl CertVerifier {
    pub(crate) fn new(pkarr_client: Client) -> Self { panic!("STUB: not implemented") }
}

impl From<Client> for CertVerifier {
    fn from(pkarr_client: Client) -> Self { panic!("STUB: not implemented") }
}

impl From<Client> for rustls::ClientConfig {
    
    fn from(client: Client) -> Self { panic!("STUB: not implemented") }
}

fn create_client_config_with_ring() -> DangerousClientConfigBuilder { panic!("STUB: not implemented") }

impl Keypair {
    
    pub fn to_rpk_certified_key(&self) -> CertifiedKey { panic!("STUB: not implemented") }

    #[cfg(all(not(target_family = "wasm"), feature = "tls"))]
    
    pub fn to_rpk_rustls_server_config(&self) -> ServerConfig { panic!("STUB: not implemented") }
}

impl From<Keypair> for ServerConfig {
    fn from(keypair: Keypair) -> Self { panic!("STUB: not implemented") }
}

impl From<&Keypair> for ServerConfig {
    fn from(keypair: &Keypair) -> Self { panic!("STUB: not implemented") }
}

impl PublicKey {
    
    pub fn to_public_key_der(&self) -> Document { panic!("STUB: not implemented") }
}
