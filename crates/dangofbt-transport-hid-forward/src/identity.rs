//! Machine-local, self-signed Ed25519 identity. TLS proves possession of
//! the key. The application binds consent to the certificate and TLS exporter.
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use dangofbt_protocol::hid_forward::ALPN;
use quinn_proto::{
    ClientConfig, ServerConfig, TransportConfig,
    crypto::rustls::{QuicClientConfig, QuicServerConfig},
};
use ring::{
    digest, hmac,
    rand::{SecureRandom, SystemRandom},
};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{DigitallySignedStruct, DistinguishedName, Error, SignatureScheme};

pub(crate) type Fingerprint = [u8; 32];
pub(crate) type Secret = [u8; 16];

pub(crate) fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| io::Error::other("system randomness unavailable"))?;
    Ok(bytes)
}

pub(crate) fn encode(bytes: &[u8]) -> String {
    B64.encode(bytes)
}
pub(crate) fn decode<const N: usize>(s: &str) -> io::Result<[u8; N]> {
    B64.decode(s)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid pairing data"))
}

pub(crate) fn save_private(path: &Path, bytes: &[u8], replace: bool) -> io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("missing configuration directory"))?;
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!(".hid-forward-{}.tmp", encode(&random::<12>()?)));
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        // Android's app sandbox denies hard links even in getFilesDir().
        // Serialize first creation before renaming a complete key into place.
        // The lock file must have a stable inode across competing processes.
        let _guard = if replace {
            None
        } else {
            let guard = options
                .create_new(false)
                .create(true)
                .truncate(false)
                .read(true)
                .open(dir.join("hid_forward_identity.lock"))?;
            guard.lock()?;
            if path.try_exists()? {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            Some(guard)
        };
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn fingerprint(cert: &CertificateDer<'_>) -> Fingerprint {
    digest::digest(&digest::SHA256, cert.as_ref())
        .as_ref()
        .try_into()
        .expect("SHA-256 is 32 bytes")
}

pub(crate) struct Identity {
    key: PrivatePkcs8KeyDer<'static>,
    cert: CertificateDer<'static>,
    pub fp: Fingerprint,
}

impl Identity {
    pub(crate) fn load(dir: &Path) -> io::Result<Self> {
        let path = dir.join("hid_forward_identity.der");
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let key =
                    rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519).map_err(io::Error::other)?;
                let cert = rcgen::CertificateParams::new(vec!["dangofbt.local".to_owned()])
                    .and_then(|p| p.self_signed(&key))
                    .map_err(io::Error::other)?;
                // Two concatenated DER objects, PKCS#8 followed by the certificate.
                let mut bytes = key.serialize_der();
                bytes.extend_from_slice(cert.der().as_ref());
                match save_private(&path, &bytes, false) {
                    Ok(()) => bytes,
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => fs::read(&path)?,
                    Err(e) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        // Ring's Ed25519 PKCS#8 v2 fits in a short-form DER sequence.
        let bad = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid HID forwarding identity",
            )
        };
        let [0x30, len @ 1..=127, ..] = bytes.as_slice() else {
            return Err(bad());
        };
        let (key, cert) = bytes
            .split_at_checked(2 + usize::from(*len))
            .ok_or_else(bad)?;
        let key = PrivatePkcs8KeyDer::from(key.to_vec());
        let cert = CertificateDer::from(cert.to_vec());
        verify_self_signed(&cert, &[], UnixTime::now(), true).map_err(|_| bad())?;
        Ok(Self {
            fp: fingerprint(&cert),
            key,
            cert,
        })
    }

    pub(crate) fn server(&self) -> io::Result<ServerConfig> {
        let mut tls = rustls::ServerConfig::builder_with_provider(Arc::new(provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(io::Error::other)?
            .with_client_cert_verifier(Arc::new(Verifier))
            .with_single_cert(vec![self.cert.clone()], self.key.clone_key().into())
            .map_err(io::Error::other)?;
        tls.alpn_protocols = vec![ALPN.to_vec()];
        tls.max_early_data_size = 0;
        tls.send_tls13_tickets = 0;
        let mut config = ServerConfig::with_crypto(Arc::new(
            QuicServerConfig::try_from(tls).map_err(io::Error::other)?,
        ));
        config.transport_config(transport(true));
        Ok(config)
    }

    pub(crate) fn client(&self) -> io::Result<ClientConfig> {
        let mut tls = rustls::ClientConfig::builder_with_provider(Arc::new(provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(io::Error::other)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Verifier))
            .with_client_auth_cert(vec![self.cert.clone()], self.key.clone_key().into())
            .map_err(io::Error::other)?;
        tls.alpn_protocols = vec![ALPN.to_vec()];
        tls.resumption = rustls::client::Resumption::disabled();
        tls.enable_early_data = false;
        let mut config = ClientConfig::new(Arc::new(
            QuicClientConfig::try_from(tls).map_err(io::Error::other)?,
        ));
        config.transport_config(transport(false));
        Ok(config)
    }
}

pub(crate) fn transport(host: bool) -> Arc<TransportConfig> {
    let mut config = TransportConfig::default();
    config
        .initial_mtu(1200)
        .mtu_discovery_config(None)
        .enable_segmentation_offload(false)
        .max_idle_timeout(Some(
            Duration::from_secs(10).try_into().expect("ten seconds"),
        ))
        .keep_alive_interval(Some(Duration::from_secs(5)))
        .send_window(128 * 1024)
        .receive_window((256u32 * 1024).into())
        .stream_receive_window((64u32 * 1024).into())
        .datagram_receive_buffer_size(Some(32 * 1024))
        .datagram_send_buffer_size(1150)
        .max_concurrent_uni_streams(0u8.into())
        // Stream 0 only. The host grants device streams after authorization.
        .max_concurrent_bidi_streams(u8::from(host).into());
    Arc::new(config)
}

#[expect(
    deprecated,
    reason = "QUIC and the native shell share the ring provider on mobile and desktop"
)]
fn provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::ring::default_provider()
}

#[derive(Debug)]
struct Verifier;

fn verify_self_signed(
    cert: &CertificateDer<'_>,
    chain: &[CertificateDer<'_>],
    now: UnixTime,
    server: bool,
) -> Result<(), Error> {
    let invalid = || Error::InvalidCertificate(rustls::CertificateError::BadSignature);
    if !chain.is_empty() || cert.len() > 4096 {
        return Err(invalid());
    }
    let leaf = webpki::EndEntityCert::try_from(cert).map_err(|_| invalid())?;
    let anchor = webpki::anchor_from_trusted_cert(cert).map_err(|_| invalid())?;
    let usage = if server {
        webpki::KeyUsage::server_auth()
    } else {
        webpki::KeyUsage::client_auth()
    };
    leaf.verify_for_usage(
        &[webpki::ring::ED25519],
        &[anchor],
        &[],
        now,
        usage,
        None,
        None,
    )
    .map_err(|_| invalid())?;
    Ok(())
}

macro_rules! certificate_verify {
    () => {
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            vec![SignatureScheme::ED25519]
        }
        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            Err(Error::General("TLS 1.3 required".into()))
        }
        fn verify_tls13_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            sig: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            if sig.scheme != SignatureScheme::ED25519 {
                return Err(Error::InvalidCertificate(
                    rustls::CertificateError::BadSignature,
                ));
            }
            rustls::crypto::verify_tls13_signature(
                message,
                cert,
                sig,
                &provider().signature_verification_algorithms,
            )
        }
    };
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        verify_self_signed(cert, chain, now, true)?;
        Ok(ServerCertVerified::assertion())
    }
    certificate_verify!();
}
impl ClientCertVerifier for Verifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    fn client_auth_mandatory(&self) -> bool {
        true
    }
    fn verify_client_cert(
        &self,
        cert: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        verify_self_signed(cert, chain, now, false)?;
        Ok(ClientCertVerified::assertion())
    }
    certificate_verify!();
}

/// The role and both authenticated certificates are part of every export.
pub(crate) struct Binding {
    pub peer: Fingerprint,
    pub sas: String,
    pub relay: [u8; 32],
    pub host: [u8; 32],
    pub reconnect: [u8; 32],
}

impl Binding {
    pub(crate) fn new(
        conn: &quinn_proto::Connection,
        local: Fingerprint,
        is_host: bool,
    ) -> io::Result<Self> {
        let session = conn.crypto_session();
        let certs = session
            .peer_identity()
            .and_then(|c| c.downcast::<Vec<CertificateDer<'static>>>().ok())
            .ok_or_else(|| io::Error::other("missing peer identity"))?;
        let peer = fingerprint(
            certs
                .first()
                .ok_or_else(|| io::Error::other("missing certificate"))?,
        );
        if peer == local {
            return Err(io::Error::other("cannot forward to the same identity"));
        }
        let (host, relay) = if is_host {
            (local, peer)
        } else {
            (peer, local)
        };
        let export = |role: &[u8]| -> io::Result<[u8; 32]> {
            let mut bytes = [0; 32];
            let context = [role, host.as_slice(), relay.as_slice()].concat();
            session
                .export_keying_material(&mut bytes, b"EXPORTER-dangofbt-hid-v1", &context)
                .map_err(|_| io::Error::other("TLS exporter unavailable"))?;
            Ok(bytes)
        };
        let sas = export(b"sas")?;
        Ok(Self {
            peer,
            sas: format!(
                "{:08X}",
                u32::from_be_bytes(sas[..4].try_into().expect("four bytes"))
            ),
            relay: export(b"relay->host")?,
            host: export(b"host->relay")?,
            reconnect: export(b"trusted")?,
        })
    }
}

pub(crate) fn proof(key: &Secret, channel: &[u8; 32]) -> [u8; 32] {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), channel)
        .as_ref()
        .try_into()
        .expect("SHA-256 is 32 bytes")
}

pub(crate) fn verifies(key: &Secret, channel: &[u8; 32], proof: &[u8; 32]) -> bool {
    hmac::verify(&hmac::Key::new(hmac::HMAC_SHA256, key), channel, proof).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Barrier, thread};

    #[test]
    fn competing_first_launches_install_one_complete_private_identity() {
        let dir = std::env::temp_dir().join(format!(
            "dhid-identity-{}",
            encode(&random::<12>().unwrap())
        ));
        let barrier = Barrier::new(8);
        let fingerprints = thread::scope(|scope| {
            let workers: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        Identity::load(&dir).unwrap().fp
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect::<Vec<_>>()
        });
        let saved = Identity::load(&dir).unwrap().fp;
        assert!(fingerprints.iter().all(|&fp| fp == saved));
        for entry in fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            assert!(!entry.file_name().to_string_lossy().ends_with(".tmp"));
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(
                    entry.metadata().unwrap().permissions().mode() & 0o777,
                    0o600
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
