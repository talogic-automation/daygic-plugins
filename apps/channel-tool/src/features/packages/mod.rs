//! Plugin packages (`<id>-<version>.daygic-plugin`): pack and verify.

mod pack_handler;
mod pack_plugin_use_case;
mod package_digest_algorithm;
mod verify_package_use_case;

pub use pack_handler::run_pack;
#[cfg(test)]
pub(crate) use verify_package_use_case::tests::pack_plugin_for_tests;
pub use verify_package_use_case::verify_package;
