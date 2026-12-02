//! Ed25519 key pairs and signatures (only the publisher signs; the checks are in
//! daygic-plugin-contract).

mod signing_client;

pub use signing_client::{new_key_pair, sign, signing_key_from};
