//! The Rust guest crate for daygic plugins (ADR 0037 in daygic): the bindings of the WIT world,
//! the `export_plugin!` macro, HTTP through the host, and TLS connections the host opens. A plugin implements
//! [`world::Guest`] and calls `daygic_plugin_sdk::world::export_plugin!(MyPlugin);` once.
//!
//! With the `testing` feature, `testing::FakeHttp` answers HTTP in native tests.

pub mod http;
#[cfg(feature = "testing")]
pub mod testing;
pub mod tls;
pub mod world;
