//! The Google Drive API (`www.googleapis.com/drive/v3`): files, text content, folders, shares
//! and the bin. It never deletes a file.

mod drive_api_client;
mod drive_api_contract;
mod drive_api_mapper;

pub use drive_api_client::DriveApi;
