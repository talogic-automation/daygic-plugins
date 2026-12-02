//! The checks daygic and the channel tool share (ADR 0037 in daygic): Ed25519 signatures of
//! the channel index and of plugin packages, the bytes a package signature covers, and the
//! check that a package holds a WebAssembly component whose manifest is valid.

mod ed25519_signature_validator;
mod package_message_algorithm;
mod package_validator;
mod signed_index_validator;

pub use ed25519_signature_validator::verify_signature;
pub use package_message_algorithm::{is_component, package_message, sha256_hex};
pub use package_validator::{verify_package, VerifiedPackage};
pub use signed_index_validator::verify_signed_index;
