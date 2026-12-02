//! What a package signature covers, and the check that a file is a WebAssembly component.

use crate::integrations::signing::sha256;

/// The first 8 bytes of a WebAssembly component (layer 1), unlike a core module's.
const COMPONENT_HEADER: [u8; 8] = [0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00];

/// The bytes a package signature covers: the SHA-256 of `plugin.json` and then the SHA-256
/// of `plugin.wasm` (64 bytes).
///
/// # Parameters
///
/// - `manifest`: the bytes of `plugin.json`.
/// - `wasm`: the bytes of `plugin.wasm`.
///
/// # Returns
///
/// The 64 bytes to sign.
pub fn package_message(manifest: &[u8], wasm: &[u8]) -> Vec<u8> {
    let mut message = sha256(manifest).to_vec();
    message.extend_from_slice(&sha256(wasm));
    message
}

/// Whether `wasm` is a WebAssembly component, not a core module.
///
/// # Parameters
///
/// - `wasm`: the file's bytes.
///
/// # Returns
///
/// `true` for a component.
pub fn is_component(wasm: &[u8]) -> bool {
    wasm.starts_with(&COMPONENT_HEADER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_both_files_and_knows_a_component() {
        assert_eq!(package_message(b"{}", b"w").len(), 64);
        assert_ne!(package_message(b"{}", b"w"), package_message(b"{}", b"x"));
        assert!(is_component(&[
            0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00, 1
        ]));
        assert!(!is_component(&[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00
        ]));
    }
}
