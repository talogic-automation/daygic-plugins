//! A Google Drive action, read from its capability and payload.

use daygic_plugin_contract::capabilities::{
    DriveFileCreate, DriveFileMove, DriveFileShare, DriveFileTrash, DriveFileUpdate,
};

/// What the plugin was asked to do. There is no delete.
#[derive(Debug, Clone)]
pub enum FileAction {
    /// `drive.file.create`.
    Create(DriveFileCreate),
    /// `drive.file.update`.
    Update(DriveFileUpdate),
    /// `drive.file.move`.
    Move(DriveFileMove),
    /// `drive.file.share`.
    Share(DriveFileShare),
    /// `drive.file.trash`.
    Trash(DriveFileTrash),
}

impl FileAction {
    /// The file the action changes.
    ///
    /// # Returns
    ///
    /// The file id, or `None` for a new file.
    pub fn file_id(&self) -> Option<&str> {
        match self {
            FileAction::Create(_) => None,
            FileAction::Update(update) => Some(update.file_id.trim()),
            FileAction::Move(moving) => Some(moving.file_id.trim()),
            FileAction::Share(share) => Some(share.file_id.trim()),
            FileAction::Trash(trash) => Some(trash.file_id.trim()),
        }
    }
}
