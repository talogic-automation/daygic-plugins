//! The plugin manifest (`plugin.json`): its JSON Schema, the type generated from it, and (with
//! the `validate` feature) the check against the schema itself.

mod plugin_manifest_contract;
#[cfg(feature = "validate")]
mod plugin_manifest_validator;

pub use plugin_manifest_contract::{PluginManifest, MANIFEST_SCHEMA};
#[cfg(feature = "validate")]
pub use plugin_manifest_validator::{check_owners, validate_manifest};
