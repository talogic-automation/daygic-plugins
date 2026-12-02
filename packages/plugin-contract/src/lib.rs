//! The daygic plugin contract (ADR 0022 in daygic): the WIT world in `wit/`, the JSON Schemas
//! of the standard capabilities and of the plugin manifest in `schemas/`, and the Rust types
//! generated from those schemas. The schemas are the source of truth; nobody writes these
//! types by hand.

pub mod capabilities;
pub mod manifest;
