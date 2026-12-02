//! The channel index (`index.json`): fill in a released package, sign, and verify.

mod index_handler;
mod set_package_use_case;
mod sign_index_use_case;
mod verify_index_use_case;
mod version_entry_mapper;

pub use index_handler::{run_set_package, run_sign_index, run_verify};
