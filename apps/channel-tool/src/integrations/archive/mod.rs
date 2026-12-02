//! Zip archives: the `.daygic-plugin` package format.

mod zip_archive_client;

#[cfg(test)]
pub use zip_archive_client::read_entries;
pub use zip_archive_client::write_entries;
