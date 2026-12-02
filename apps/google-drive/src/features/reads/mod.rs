//! Reads on demand: search, read a file, and "Read my history" pages. Nothing is kept.

mod read_file_use_case;
mod read_history_use_case;
mod search_files_use_case;

pub use read_file_use_case::read_file;
pub use read_history_use_case::{read_history, HistoryQuery};
pub use search_files_use_case::search_files;
