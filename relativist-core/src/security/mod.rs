//! Security: token authentication and optional TLS (SPEC-10).
//!
//! Implements the 3-tier security model:
//! - Tier 1 (Development): No auth, no TLS, localhost only
//! - Tier 2 (Private Network): Token auth, no TLS
//! - Tier 3 (Production): Token auth + TLS 1.3

pub mod error;
pub mod token;

#[cfg(feature = "tls")]
pub mod tls;

pub use error::{SecurityError, TokenError};
pub use token::AuthToken;

use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;

/// The three security tiers (SPEC-10 R1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum SecurityTier {
    /// Tier 1: No auth, no TLS, localhost only.
    Development,
    /// Tier 2: Token auth, no TLS.
    PrivateNetwork,
    /// Tier 3: Token auth + TLS 1.3.
    Production,
}

/// Security configuration, assembled from CLI flags (SPEC-10 Section 4.2).
#[derive(Debug, Clone)]
pub struct SecurityConfig {
    /// The active security tier (detected from CLI flags, not directly configured).
    pub tier: SecurityTier,
    /// Authentication token. None for Tier 1.
    pub token: Option<AuthToken>,
    /// Maximum concurrent connections (SPEC-10 R31).
    pub max_connections: usize,
    /// Connection idle timeout (SPEC-10 R32).
    pub idle_timeout: Duration,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            tier: SecurityTier::Development,
            token: None,
            max_connections: 1024,
            idle_timeout: Duration::from_secs(30),
        }
    }
}

/// Detect the security tier from CLI flags (SPEC-10 R3).
///
/// - No `--token` and no TLS flags → Tier 1 (Development)
/// - `--token` present, no TLS flags → Tier 2 (PrivateNetwork)
/// - `--token` present + TLS flags → Tier 3 (Production)
pub fn detect_tier(has_token: bool, has_tls: bool) -> SecurityTier {
    match (has_token, has_tls) {
        (false, _) => SecurityTier::Development,
        (true, false) => SecurityTier::PrivateNetwork,
        (true, true) => SecurityTier::Production,
    }
}

/// Write the generated token to a file (SPEC-10 R12).
///
/// The file is born under a temporary name, on Unix with mode 0600 (owner
/// read/write only), and then takes the place of `path`. So nobody else can read
/// it at any moment, and a link that waits at `path` is replaced, not followed.
/// A device, a socket, a pipe or a folder at `path` is left there, with an error.
/// On other platforms, uses default permissions.
pub fn write_token_file(token: &AuthToken, path: &Path) -> Result<(), SecurityError> {
    use std::io::Write;

    // `rename` would put a plain file in the place of `/dev/null`.
    if std::fs::symlink_metadata(path).is_ok_and(|m| !m.is_file() && !m.is_symlink()) {
        return Err(SecurityError::Config(format!(
            "token file {:?} exists and is not a regular file or a link",
            path
        )));
    }

    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{:016x}.tmp", rand::random::<u64>()));
    let temporary = path.with_file_name(name);
    let failed = |e: std::io::Error| {
        SecurityError::Config(format!("failed to write token file {:?}: {}", path, e))
    };

    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    // If this fails, the file at `temporary` is not ours to remove.
    let mut file = options.open(&temporary).map_err(failed)?;
    let written = file.write_all(token.to_base64().as_bytes()).and_then(|()| {
        drop(file);
        std::fs::rename(&temporary, path)
    });
    if let Err(e) = written {
        let _ = std::fs::remove_file(&temporary);
        return Err(failed(e));
    }

    tracing::info!(path = ?path, "wrote token file");
    Ok(())
}

/// Emit security warnings for network binding (SPEC-10 R7, R8).
pub fn check_bind_warnings(bind: &SocketAddr, has_token: bool) {
    if bind.ip().is_unspecified() {
        tracing::warn!(
            "Binding to all interfaces (0.0.0.0). \
             Ensure authentication is enabled for non-trusted networks."
        );
        if !has_token {
            tracing::warn!(
                "No authentication configured while binding to all interfaces. \
                 Use --token for production deployments."
            );
        }
    }
}

/// Build a SecurityConfig from CLI flags (SPEC-10 R1-R3, TASK-0138).
///
/// TLS flags are always refused: without a token by SPEC-10 R4, and with one
/// because no transport encrypts yet.
///
/// `token_flag`: value of --token (None = absent, Some("auto") = generate, Some(base64) = decode)
/// `has_tls`: whether TLS flags were provided
pub fn build_security_config(
    token_flag: Option<&str>,
    has_tls: bool,
) -> Result<SecurityConfig, SecurityError> {
    let token = match token_flag {
        None => None,
        Some("auto") => {
            let t = AuthToken::generate();
            tracing::info!(token = %t.to_base64(), "Worker authentication token");
            Some(t)
        }
        Some(value) => {
            let t = AuthToken::from_base64(value)?;
            tracing::info!("Using provided authentication token");
            Some(t)
        }
    };

    let has_token = token.is_some();
    let tier = detect_tier(has_token, has_tls);

    // SPEC-10 R4: TLS without token SHOULD be rejected
    if has_tls && !has_token {
        return Err(SecurityError::Config(
            "TLS flags provided without --token. \
             TLS without token auth is insecure (any host can register)."
                .into(),
        ));
    }

    // No transport does a TLS handshake yet (#56), so Tier 3 would send the
    // token and the data in clear under the name `Production`.
    if tier == SecurityTier::Production {
        return Err(SecurityError::TlsConfig(
            "the TCP transport does not support TLS yet, so the connection would not be encrypted. \
             Remove the --tls-* flags and use a private network, a VPN or an SSH tunnel."
                .into(),
        ));
    }

    tracing::info!(tier = ?tier, "security tier detected");

    Ok(SecurityConfig {
        tier,
        token,
        max_connections: 1024,
        idle_timeout: Duration::from_secs(30),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_tier_development() {
        assert_eq!(detect_tier(false, false), SecurityTier::Development);
    }

    #[test]
    fn test_detect_tier_development_tls_without_token() {
        // TLS without token → still Development (SPEC-10 R4 says SHOULD reject,
        // but detection returns Development; validation happens elsewhere)
        assert_eq!(detect_tier(false, true), SecurityTier::Development);
    }

    #[test]
    fn test_detect_tier_private_network() {
        assert_eq!(detect_tier(true, false), SecurityTier::PrivateNetwork);
    }

    #[test]
    fn test_detect_tier_production() {
        assert_eq!(detect_tier(true, true), SecurityTier::Production);
    }

    #[test]
    fn test_security_tier_serialize() {
        let json = serde_json::to_string(&SecurityTier::Development).unwrap();
        assert!(json.contains("Development"));
    }

    #[test]
    fn test_security_config_default() {
        let config = SecurityConfig::default();
        assert_eq!(config.tier, SecurityTier::Development);
        assert!(config.token.is_none());
        assert_eq!(config.max_connections, 1024);
        assert_eq!(config.idle_timeout, Duration::from_secs(30));
    }

    #[test]
    fn test_build_security_config_no_token() {
        let config = build_security_config(None, false).unwrap();
        assert_eq!(config.tier, SecurityTier::Development);
        assert!(config.token.is_none());
    }

    #[test]
    fn test_build_security_config_auto_token() {
        let config = build_security_config(Some("auto"), false).unwrap();
        assert_eq!(config.tier, SecurityTier::PrivateNetwork);
        assert!(config.token.is_some());
    }

    #[test]
    fn test_build_security_config_explicit_token() {
        let token = AuthToken::generate();
        let b64 = token.to_base64();
        let config = build_security_config(Some(&b64), false).unwrap();
        assert_eq!(config.tier, SecurityTier::PrivateNetwork);
        assert!(config.token.is_some());
        assert!(config.token.unwrap().verify(&token));
    }

    #[test]
    fn test_build_security_config_tls_without_token_rejected() {
        let result = build_security_config(None, true);
        assert!(result.is_err());
    }

    #[cfg(feature = "tls")]
    #[test]
    fn test_coordinator_asks_for_tls_with_any_of_its_flags() {
        use crate::config::{Cli, Command};
        use clap::Parser;

        let asks = |flags: &[&str]| {
            let line = ["relativist", "coordinator", "-w", "1", "-i", "net.bin"];
            let cli = Cli::try_parse_from(line.iter().chain(flags)).unwrap();
            match cli.command {
                Command::Coordinator(args) => args.asks_for_tls(),
                _ => panic!("expected Coordinator"),
            }
        };
        assert!(!asks(&[]));
        assert!(asks(&["--tls-cert", "cert.pem"]));
        assert!(asks(&["--tls-key", "key.pem"]));
    }

    #[test]
    fn test_build_security_config_tls_with_token_refused_until_transport_has_tls() {
        let error = build_security_config(Some("auto"), true).unwrap_err();
        assert!(matches!(error, SecurityError::TlsConfig(_)), "{error}");
        assert!(error.to_string().contains("not be encrypted"), "{error}");
    }

    #[test]
    fn test_build_security_config_invalid_token() {
        let result = build_security_config(Some("not-valid-base64!!!"), false);
        assert!(result.is_err());
    }

    #[test]
    fn test_write_token_file() {
        let token = AuthToken::generate();
        let path = std::env::temp_dir().join("relativist_test_token");
        write_token_file(&token, &path).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        let restored = AuthToken::from_base64(&content).unwrap();
        assert!(token.verify(&restored));

        let _ = std::fs::remove_file(&path);
    }

    /// A link at the path of the token must not send it into the file behind, and
    /// whatever was there before must not lend it its permissions.
    #[cfg(unix)]
    #[test]
    fn test_write_token_file_replaces_a_link_and_is_private() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let (path, target) = (dir.path().join("token"), dir.path().join("target"));
        std::fs::write(&target, "before").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();

        let token = AuthToken::generate();
        write_token_file(&token, &path).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "before");
        let meta = std::fs::symlink_metadata(&path).unwrap();
        assert!(meta.is_file());
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(token.verify(&AuthToken::from_base64(&saved).unwrap()));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2); // no temporary file stays
    }

    /// A file that is already beside the token belongs to somebody else.
    #[test]
    fn test_write_token_file_leaves_other_files_alone() {
        let dir = tempfile::tempdir().unwrap();
        let other = dir.path().join(format!("token.{}.tmp", std::process::id()));
        std::fs::write(&other, "not ours").unwrap();

        write_token_file(&AuthToken::generate(), &dir.path().join("token")).unwrap();

        assert_eq!(std::fs::read_to_string(&other).unwrap(), "not ours");
    }

    /// A socket stands for any special file: a device needs root to create.
    #[cfg(unix)]
    #[test]
    fn test_write_token_file_refuses_a_special_file() {
        use std::os::unix::fs::FileTypeExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("token");
        let _socket = std::os::unix::net::UnixListener::bind(&path).unwrap();

        let error = write_token_file(&AuthToken::generate(), &path).unwrap_err();

        assert!(error.to_string().contains("not a regular file"), "{error}");
        let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
        assert!(kind.is_socket());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn test_check_bind_warnings_localhost() {
        // Should not panic — just verify it runs
        let addr: SocketAddr = "127.0.0.1:9000".parse().unwrap();
        check_bind_warnings(&addr, false);
    }

    #[test]
    fn test_check_bind_warnings_all_interfaces() {
        // Should not panic
        let addr: SocketAddr = "0.0.0.0:9000".parse().unwrap();
        check_bind_warnings(&addr, true);
        check_bind_warnings(&addr, false);
    }
}
