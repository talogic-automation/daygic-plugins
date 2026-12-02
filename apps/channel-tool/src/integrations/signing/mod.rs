//! Ed25519 keys, signatures and SHA-256 digests.

mod signing_client;

pub use signing_client::{new_key_pair, sha256, sha256_hex, sign, signing_key_from, verify};
