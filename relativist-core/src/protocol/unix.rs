//! Unix domain socket transport for same-host communication (SPEC-17, Section 3.3).
//!
//! Bypasses the kernel TCP/IP stack entirely. Published benchmarks show
//! 2-3x lower latency and up to 7x higher throughput vs TCP loopback.
//!
//! Only available on `cfg(unix)` platforms (Linux, macOS, FreeBSD).

#[cfg(unix)]
use std::path::PathBuf;

#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};

#[cfg(unix)]
use super::error::ProtocolError;
#[cfg(unix)]
use super::transport::{Transport, TransportStream};

/// Unix domain socket transport for same-host communication (SPEC-17 R10).
///
/// Does NOT apply TLS wrapping, even when the `tls` feature is enabled (R13).
/// Unix domain sockets provide OS-level access control; encryption on the
/// same host adds overhead with no security benefit.
#[cfg(unix)]
pub struct UnixTransport {
    /// Path to the Unix domain socket file.
    socket_path: PathBuf,
    /// Whether `listen()` creates the folder of the socket.
    creates_dir: bool,
    /// The listener, created on `listen()`.
    listener: Option<UnixListener>,
}

#[cfg(unix)]
impl UnixTransport {
    /// Create a new Unix transport with the given socket path.
    pub fn new(socket_path: PathBuf) -> Self {
        Self {
            socket_path,
            creates_dir: false,
            listener: None,
        }
    }

    /// Like [`new`](Self::new), but `listen()` creates the folder of the socket if it is missing,
    /// and only the user can enter it (mode 0700). For the default path (R11).
    pub(super) fn in_private_dir(socket_path: PathBuf) -> Self {
        Self {
            creates_dir: true,
            ..Self::new(socket_path)
        }
    }
}

#[cfg(unix)]
#[async_trait::async_trait]
impl Transport for UnixTransport {
    async fn listen(&mut self) -> Result<(), ProtocolError> {
        if let (true, Some(dir)) = (self.creates_dir, self.socket_path.parent()) {
            use std::os::unix::fs::DirBuilderExt;
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .map_err(ProtocolError::ConnectionLost)?;
        }

        // Remove stale socket file if it exists (R12, R44)
        if self.socket_path.exists() {
            tracing::warn!(
                path = %self.socket_path.display(),
                "Removing stale Unix socket file"
            );
            std::fs::remove_file(&self.socket_path).map_err(ProtocolError::ConnectionLost)?;
        }

        let listener =
            UnixListener::bind(&self.socket_path).map_err(ProtocolError::ConnectionLost)?;
        tracing::info!(
            path = %self.socket_path.display(),
            backend = "unix",
            "Transport listening"
        );
        self.listener = Some(listener);
        Ok(())
    }

    async fn accept(&mut self) -> Result<TransportStream, ProtocolError> {
        let listener = self
            .listener
            .as_ref()
            .ok_or_else(|| ProtocolError::UnexpectedMessage {
                expected: "listen() called before accept()",
                received: "UnixTransport::accept called before listen".to_string(),
            })?;
        let (stream, _peer_addr) = listener
            .accept()
            .await
            .map_err(ProtocolError::ConnectionLost)?;
        tracing::debug!(backend = "unix", "Unix connection accepted");
        Ok(Box::pin(stream))
    }

    async fn connect(&mut self) -> Result<TransportStream, ProtocolError> {
        let stream = UnixStream::connect(&self.socket_path)
            .await
            .map_err(ProtocolError::ConnectionLost)?;
        tracing::info!(
            path = %self.socket_path.display(),
            backend = "unix",
            "Transport connected"
        );
        Ok(Box::pin(stream))
    }
}

// Tests are cfg(unix) only — they will not run on Windows.
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::protocol::frame::{recv_frame, send_frame};
    use crate::protocol::types::Message;

    // TR2: UnixTransport round-trip (R10, R2)
    #[tokio::test]
    async fn test_unix_transport_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let sock_path = dir.path().join("tr2.sock");

        let mut server = UnixTransport::new(sock_path.clone());
        server.listen().await.unwrap();

        let mut client = UnixTransport::new(sock_path.clone());

        let connect_handle = tokio::spawn(async move {
            let mut stream = client.connect().await.unwrap();
            send_frame(&mut stream, &Message::Shutdown).await.unwrap();
        });

        let mut server_stream = server.accept().await.unwrap();
        let (msg, _) = recv_frame(&mut server_stream, 1_073_741_824).await.unwrap();
        assert!(matches!(msg, Message::Shutdown));

        connect_handle.await.unwrap();
    }

    // R11: the folder of the default socket is created on the first run, closed to other users
    #[tokio::test]
    async fn test_listen_creates_the_private_dir() {
        use std::os::unix::fs::PermissionsExt;
        let home = tempfile::tempdir().unwrap();
        let sock_path = home.path().join(".relativist/run/relativist.sock");

        let mut server = UnixTransport::in_private_dir(sock_path.clone());
        server.listen().await.unwrap();
        let dir = std::fs::metadata(sock_path.parent().unwrap()).unwrap();
        assert_eq!(dir.permissions().mode() & 0o777, 0o700);

        // A second run finds the folder and the stale socket.
        drop(server);
        let mut server = UnixTransport::in_private_dir(sock_path.clone());
        server.listen().await.unwrap();
        UnixTransport::new(sock_path).connect().await.unwrap();
    }

    // A path given by the user is used as it is: a missing folder is an error, not a new folder
    #[tokio::test]
    async fn test_listen_does_not_create_the_dir_of_a_given_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        let mut server = UnixTransport::new(missing.join("a.sock"));
        assert!(server.listen().await.is_err());
        assert!(!missing.exists());
    }

    // TR3: Stale socket cleanup (R12, R44)
    #[tokio::test]
    async fn test_unix_transport_stale_socket() {
        let dir = tempfile::tempdir().unwrap();
        let sock_path = dir.path().join("tr3.sock");
        // Create a stale file
        std::fs::write(&sock_path, "stale").unwrap();
        assert!(sock_path.exists());

        let mut server = UnixTransport::new(sock_path.clone());
        // listen() should succeed despite stale file
        server.listen().await.unwrap();
    }
}
