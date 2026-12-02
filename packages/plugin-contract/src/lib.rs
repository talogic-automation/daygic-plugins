//! The daygic plugin contract (ADR 0037 in daygic): the JSON Schemas of the standard
//! capabilities, the plugin manifest and the channel index in `schemas/`, and the Rust types
//! generated from those schemas. The schemas are the source of truth; nobody writes these
//! types by hand. The WIT world is in the SDK crate (`packages/plugin-sdk/wit/`).

pub mod capabilities;
pub mod channel;
pub mod manifest;
#[cfg(feature = "validate")]
mod schema_check;
#[cfg(feature = "validate")]
pub mod signature;
