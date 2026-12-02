//! A TLS connection the host opened, read and written like a socket.

use std::io::{self, Read, Write};

use crate::world::plugin_world_contract::daygic::plugin::tls::{connect, Connection};

/// A TLS connection to a server whose certificate the host checked.
pub struct HostTlsStream {
    connection: Connection,
}

fn io_error(kind: io::ErrorKind, message: String) -> io::Error {
    io::Error::new(kind, message)
}

/// Opens a TLS connection through the host.
///
/// # Parameters
///
/// - `host`: the server name. The pair `host:port` must be in the manifest's `sockets`.
/// - `port`: the port, with TLS from the start (993 for IMAP).
///
/// # Returns
///
/// The connection, as a stream.
///
/// # Errors
///
/// Returns an error when the host refuses the server, cannot reach it, or its certificate is
/// not valid for `host`.
pub fn connect_tls(host: &str, port: u16) -> io::Result<HostTlsStream> {
    connect(host, port)
        .map(|connection| HostTlsStream { connection })
        .map_err(|why| io_error(io::ErrorKind::ConnectionRefused, why))
}

impl Read for HostTlsStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let max = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        let data = self
            .connection
            .read(max)
            .map_err(|why| io_error(io::ErrorKind::ConnectionAborted, why))?;
        let count = data.len().min(buf.len());
        buf[..count].copy_from_slice(&data[..count]);
        Ok(count)
    }
}

impl Write for HostTlsStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.connection
            .write(buf)
            .map_err(|why| io_error(io::ErrorKind::ConnectionAborted, why))?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
