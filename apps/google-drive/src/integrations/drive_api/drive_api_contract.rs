//! The Google Drive shapes the plugin reads.

use serde::Serialize;

/// A file, as a search shows it and an action needs it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveFile {
    /// The file id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its type.
    pub mime_type: String,
    /// A link to it.
    pub link: Option<String>,
    /// Its folders.
    pub parents: Vec<String>,
    /// Its newest revision.
    #[serde(skip)]
    pub revision: Option<String>,
}

/// A file as "Read my history" keeps it: its details, never its content (ADR 0036 in daygic).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryFile {
    /// The file id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its type.
    pub mime_type: String,
    /// When it last changed, as Drive writes it (RFC 3339).
    pub modified_time: String,
    /// When it was made, as Drive writes it (RFC 3339).
    pub created_time: Option<String>,
    /// Its owner's name, else address.
    pub owner: Option<String>,
    /// Who changed it last, by name, else address.
    pub last_editor: Option<String>,
    /// Its first folder's id.
    #[serde(skip)]
    pub parent: Option<String>,
    /// Its folders, from the top, as names (`My Drive/Home/Bathroom`).
    pub folder: String,
    /// A link to it.
    pub link: Option<String>,
}

/// One page of files, the most recently changed first.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPage {
    /// The files.
    pub files: Vec<HistoryFile>,
    /// The page after this one, when there is one.
    pub next_page_token: Option<String>,
}
