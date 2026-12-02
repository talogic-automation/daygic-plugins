//! TLS connections the host opens and checks, as `Read + Write` streams.

mod host_tls_client;

pub use host_tls_client::{connect_tls, HostTlsStream};
