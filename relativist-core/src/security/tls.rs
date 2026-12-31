//! TLS 1.3 support via rustls, feature-gated under `tls` (SPEC-10 R20-R28a).
//!
//! Only compiled when the `tls` Cargo feature is enabled.
//! Server TLS only (no mTLS in v1).

use std::path::Path;
use std::sync::Arc;

use rustls::crypto::CryptoProvider;
use rustls::pki_types::pem::{self, PemObject};
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

use super::error::SecurityError;

/// SPEC-10 R22: TLS 1.3 exclusively, no TLS 1.2 fallback.
const TLS13_ONLY: &[&rustls::SupportedProtocolVersion] = &[&rustls::version::TLS13];

/// The provider the process installed, or aws-lc-rs (the rustls default) when it installed none.
fn crypto_provider() -> Arc<CryptoProvider> {
    CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
}

/// What is wrong with a PEM file, without quoting it: the library's own errors carry the line they
/// stopped at, which in a key file can be the key.
fn pem_problem(e: pem::Error) -> &'static str {
    match e {
        pem::Error::MissingSectionEnd { .. } => "a section has no END line",
        pem::Error::IllegalSectionStart { .. } => "a BEGIN line is malformed",
        pem::Error::Base64Decode(_) => "a section is not valid base64",
        pem::Error::NoItemsFound => "nothing of the expected kind in it",
        _ => "it cannot be read",
    }
}

/// TLS configuration for the coordinator (server side) (SPEC-10 R25).
#[derive(Clone)]
pub struct TlsServerConfig {
    /// Pre-built rustls ServerConfig from cert + key.
    pub config: Arc<rustls::ServerConfig>,
}

impl std::fmt::Debug for TlsServerConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TlsServerConfig").finish()
    }
}

impl TlsServerConfig {
    /// Load certificate and private key from PEM files (SPEC-10 R25).
    pub fn from_pem_files(cert_path: &Path, key_path: &Path) -> Result<Self, SecurityError> {
        let cert_data = std::fs::read(cert_path).map_err(|e| {
            SecurityError::Certificate(format!("failed to read cert {:?}: {}", cert_path, e))
        })?;
        let key_data = std::fs::read(key_path).map_err(|e| {
            SecurityError::Certificate(format!("failed to read key {:?}: {}", key_path, e))
        })?;

        let certs = CertificateDer::pem_slice_iter(&cert_data)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| {
                SecurityError::Certificate(format!("invalid cert PEM: {}", pem_problem(e)))
            })?;

        let key = PrivateKeyDer::from_pem_slice(&key_data).map_err(|e| {
            SecurityError::Certificate(match e {
                pem::Error::NoItemsFound => "no private key found in PEM file".into(),
                e => format!("invalid key PEM: {}", pem_problem(e)),
            })
        })?;

        let config = rustls::ServerConfig::builder_with_provider(crypto_provider())
            .with_protocol_versions(TLS13_ONLY)
            .map_err(|e| SecurityError::TlsConfig(format!("rustls config error: {}", e)))?
            .with_no_client_auth()
            .with_single_cert(certs, key)
            .map_err(|e| SecurityError::TlsConfig(format!("rustls config error: {}", e)))?;

        Ok(Self {
            config: Arc::new(config),
        })
    }
}

/// TLS configuration for workers (client side) (SPEC-10 R26).
#[derive(Clone)]
pub struct TlsClientConfig {
    /// Pre-built rustls ClientConfig from CA cert.
    pub config: Arc<rustls::ClientConfig>,
}

impl std::fmt::Debug for TlsClientConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TlsClientConfig").finish()
    }
}

impl TlsClientConfig {
    /// Load CA certificate from a PEM file (SPEC-10 R26).
    pub fn from_ca_pem(ca_path: &Path) -> Result<Self, SecurityError> {
        let ca_data = std::fs::read(ca_path).map_err(|e| {
            SecurityError::Certificate(format!("failed to read CA cert {:?}: {}", ca_path, e))
        })?;

        let ca_certs = CertificateDer::pem_slice_iter(&ca_data)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| {
                SecurityError::Certificate(format!("invalid CA PEM: {}", pem_problem(e)))
            })?;

        let mut root_store = rustls::RootCertStore::empty();
        for cert in ca_certs {
            root_store
                .add(cert)
                .map_err(|e| SecurityError::Certificate(format!("invalid CA cert: {}", e)))?;
        }

        let config = rustls::ClientConfig::builder_with_provider(crypto_provider())
            .with_protocol_versions(TLS13_ONLY)
            .map_err(|e| SecurityError::TlsConfig(format!("rustls config error: {}", e)))?
            .with_root_certificates(root_store)
            .with_no_client_auth();

        Ok(Self {
            config: Arc::new(config),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEGIN: &str = "-----BEGIN CERTIFICATE-----\n";
    const END: &str = "-----END CERTIFICATE-----\n";

    fn file(dir: &tempfile::TempDir, name: &str, text: &str) -> std::path::PathBuf {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    /// SPEC-10 R22, seen from outside: the `supported_versions` extension (type 43) of the
    /// ClientHello lists TLS 1.3 (0x0304) and nothing else.
    #[test]
    fn client_hello_offers_tls13_only() {
        let dir = tempfile::tempdir().unwrap();
        let ca = file(&dir, "ca", "no certificate here\n");
        let config = TlsClientConfig::from_ca_pem(&ca).unwrap().config;
        let name = rustls::pki_types::ServerName::try_from("localhost").unwrap();
        let mut client = rustls::ClientConnection::new(config, name).unwrap();
        let mut hello = Vec::new();
        client.write_tls(&mut hello).unwrap();

        let only_tls13 = [0, 43, 0, 3, 2, 3, 4];
        assert!(
            hello.windows(only_tls13.len()).any(|w| w == only_tls13),
            "no supported_versions extension with TLS 1.3 alone in {hello:02x?}"
        );
    }

    #[test]
    fn damaged_certificates_are_certificate_errors() {
        let dir = tempfile::tempdir().unwrap();
        for (name, text, problem) in [
            ("a", format!("{BEGIN}***\n{END}"), "not valid base64"),
            ("b", format!("{BEGIN}AAAA\n"), "no END line"),
            ("c", format!("{BEGIN}AAAA\n{END}"), "invalid CA cert"),
        ] {
            let ca = file(&dir, name, &text);
            let err = TlsClientConfig::from_ca_pem(&ca).unwrap_err();
            assert!(matches!(err, SecurityError::Certificate(_)), "{err:?}");
            assert!(err.to_string().contains(problem), "{name}: {err}");
        }
        let cert = file(&dir, "server", &format!("{BEGIN}AAAA\n"));
        let err = TlsServerConfig::from_pem_files(&cert, &cert).unwrap_err();
        assert!(err.to_string().contains("invalid cert PEM"), "{err}");
    }

    /// A damaged key is not "no key", and the message never repeats what the file holds.
    #[test]
    fn a_damaged_key_is_reported_without_its_content() {
        let dir = tempfile::tempdir().unwrap();
        let cert = file(&dir, "cert", &format!("{BEGIN}AAAA\n{END}"));
        let begin = BEGIN.replace("CERTIFICATE", "PRIVATE KEY");
        for (name, text) in [
            ("no-end", format!("{begin}c2VjcmV0\n")),
            ("one-line", format!("{} c2VjcmV0", begin.trim_end())),
            (
                "not-base64",
                format!(
                    "{begin}c2VjcmV0*\n{}",
                    END.replace("CERTIFICATE", "PRIVATE KEY")
                ),
            ),
        ] {
            let key = file(&dir, name, &text);
            let err = TlsServerConfig::from_pem_files(&cert, &key)
                .unwrap_err()
                .to_string();
            assert!(err.contains("invalid key PEM"), "{name}: {err}");
            assert!(
                !err.contains("c2VjcmV0") && !err.contains("99, 50, 86"),
                "{name}: {err}"
            );
        }
    }

    #[test]
    fn a_key_file_without_a_key_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let cert = file(&dir, "cert", &format!("{BEGIN}AAAA\n{END}"));
        // The certificate file passed as the key file, a likely mistake.
        let err = TlsServerConfig::from_pem_files(&cert, &cert).unwrap_err();
        assert!(
            err.to_string().contains("no private key found in PEM file"),
            "{err}"
        );
    }

    #[test]
    fn a_missing_file_is_named() {
        let missing = Path::new("/nonexistent/ca");
        let err = TlsClientConfig::from_ca_pem(missing).unwrap_err();
        assert!(err.to_string().contains("/nonexistent/ca"), "{err}");
    }
}
