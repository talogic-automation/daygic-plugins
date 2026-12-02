//! Zip archives: the `.daygic-plugin` package format.

mod zip_archive_client;

pub use zip_archive_client::{read_entries, write_entries};
