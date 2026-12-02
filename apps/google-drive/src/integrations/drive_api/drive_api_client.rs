//! The Google Drive API calls, sent through the host. Nothing here deletes a file: the bin is
//! as far as it goes.

use daygic_plugin_sdk::http::{
    read_reply, read_text_reply, HttpMethod, HttpReply, HttpRequest, HttpSend, TextBody,
};
use daygic_plugin_sdk::world::ActionError;
use serde_json::{json, Value};
use urlencoding::encode;

use super::drive_api_contract::{DriveFile, HistoryPage};
use super::drive_api_mapper::{file_of, history_file_of, multipart, quoted};

/// The Google APIs root. Its host is the only one in the manifest.
const GOOGLE_APIS: &str = "https://www.googleapis.com";

/// The service name in messages.
const SERVICE: &str = "Google Drive";

/// The multipart boundary of an upload.
const BOUNDARY: &str = "daygic-upload-7f3c1e";

/// The folder type.
const FOLDER: &str = "application/vnd.google-apps.folder";

/// The fields of a file an action needs.
const FIELDS: &str = "id,name,mimeType,webViewLink,parents,headRevisionId";

/// The fields of a file in "Read my history": no content.
const HISTORY_FIELDS: &str = "nextPageToken,files(id,name,mimeType,modifiedTime,createdTime,owners(displayName,emailAddress),lastModifyingUser(displayName,emailAddress),parents,webViewLink)";

/// The app property that holds the idempotency key of a file daygic made.
const KEY_PROPERTY: &str = "daygicKey";

/// The Google Drive API, over `http`.
pub struct DriveApi<'a, H: HttpSend> {
    http: &'a H,
}

impl<'a, H: HttpSend> DriveApi<'a, H> {
    /// The API over `http`.
    ///
    /// # Parameters
    ///
    /// - `http`: sends the requests (the host, or a fake in tests).
    ///
    /// # Returns
    ///
    /// The API.
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }

    fn send(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<Value>,
        text: Option<TextBody>,
    ) -> Result<HttpReply, ActionError> {
        self.http.send(&HttpRequest {
            method,
            url: format!("{GOOGLE_APIS}{path}"),
            body,
            text,
        })
    }

    fn json(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, ActionError> {
        read_reply(self.send(method, path, body, None)?, SERVICE)
    }

    fn list(&self, query: &str, size: usize) -> Result<Vec<DriveFile>, ActionError> {
        let path = format!(
            "/drive/v3/files?q={}&pageSize={size}&fields=files({FIELDS})",
            encode(query)
        );
        let reply = self.json(HttpMethod::Get, &path, None)?;
        Ok(reply
            .get("files")
            .and_then(Value::as_array)
            .map(|files| files.iter().map(file_of).collect())
            .unwrap_or_default())
    }

    /// Files whose name or text holds `words`, not in the bin.
    ///
    /// # Parameters
    ///
    /// - `words`: the words to find.
    ///
    /// # Returns
    ///
    /// Up to 10 files.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn search(&self, words: &str) -> Result<Vec<DriveFile>, ActionError> {
        let value = quoted(words);
        self.list(
            &format!("(name contains {value} or fullText contains {value}) and trashed = false"),
            10,
        )
    }

    /// The file daygic made with `key`.
    ///
    /// # Parameters
    ///
    /// - `key`: the idempotency key kept in the file's app properties.
    ///
    /// # Returns
    ///
    /// The file, or `None` when no file holds the key.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn find_by_key(&self, key: &str) -> Result<Option<DriveFile>, ActionError> {
        let query = format!(
            "appProperties has {{ key='{KEY_PROPERTY}' and value={} }} and trashed = false",
            quoted(key)
        );
        Ok(self.list(&query, 1)?.into_iter().next())
    }

    /// The id of the folder `name` at the top of the Drive, made when it is not there.
    ///
    /// # Parameters
    ///
    /// - `name`: the folder name.
    ///
    /// # Returns
    ///
    /// The folder id.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn folder(&self, name: &str) -> Result<String, ActionError> {
        let query = format!(
            "name = {} and mimeType = '{FOLDER}' and trashed = false and 'root' in parents",
            quoted(name)
        );
        if let Some(found) = self.list(&query, 1)?.into_iter().next() {
            return Ok(found.id);
        }
        let body = json!({ "name": name, "mimeType": FOLDER, "parents": ["root"] });
        Ok(file_of(&self.json(HttpMethod::Post, "/drive/v3/files?fields=id", Some(body))?).id)
    }

    /// Uploads a new text file, with the key in its app properties.
    ///
    /// # Parameters
    ///
    /// - `name`: the file name.
    /// - `folder_id`: the folder it goes to.
    /// - `key`: the idempotency key to keep in it.
    /// - `content`: its text.
    ///
    /// # Returns
    ///
    /// The new file.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn create(
        &self,
        name: &str,
        folder_id: &str,
        key: &str,
        content: &str,
    ) -> Result<DriveFile, ActionError> {
        let metadata = json!({
            "name": name,
            "mimeType": "text/plain",
            "parents": [folder_id],
            "appProperties": { KEY_PROPERTY: key },
        });
        let text = TextBody {
            content_type: format!("multipart/related; boundary={BOUNDARY}"),
            text: multipart(BOUNDARY, &metadata, content),
        };
        let path = format!("/upload/drive/v3/files?uploadType=multipart&fields={FIELDS}");
        let reply = read_reply(
            self.send(HttpMethod::Post, &path, None, Some(text))?,
            SERVICE,
        )?;
        Ok(file_of(&reply))
    }

    /// A file's details.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    ///
    /// # Returns
    ///
    /// The file.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn file(&self, id: &str) -> Result<DriveFile, ActionError> {
        let path = format!("/drive/v3/files/{}?fields={FIELDS}", encode(id));
        Ok(file_of(&self.json(HttpMethod::Get, &path, None)?))
    }

    /// A file's text, or that of one of its revisions. It is read on demand and never kept.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    /// - `revision`: the revision, or `None` for the newest.
    ///
    /// # Returns
    ///
    /// The text.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn content(&self, id: &str, revision: Option<&str>) -> Result<String, ActionError> {
        let path = match revision {
            Some(revision) => format!(
                "/drive/v3/files/{}/revisions/{}?alt=media",
                encode(id),
                encode(revision)
            ),
            None => format!("/drive/v3/files/{}?alt=media", encode(id)),
        };
        read_text_reply(self.send(HttpMethod::Get, &path, None, None)?, SERVICE)
    }

    /// Replaces a text file's content.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    /// - `content`: the new text.
    ///
    /// # Returns
    ///
    /// The changed file.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn replace(&self, id: &str, content: &str) -> Result<DriveFile, ActionError> {
        let path = format!(
            "/upload/drive/v3/files/{}?uploadType=media&fields={FIELDS}",
            encode(id)
        );
        let text = TextBody {
            content_type: "text/plain; charset=UTF-8".into(),
            text: content.into(),
        };
        let reply = read_reply(
            self.send(HttpMethod::Patch, &path, None, Some(text))?,
            SERVICE,
        )?;
        Ok(file_of(&reply))
    }

    /// Moves a file: adds `to` to its folders and takes away `from`.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    /// - `to`: the folder ids to add, comma-separated.
    /// - `from`: the folder ids to take away, comma-separated.
    ///
    /// # Returns
    ///
    /// The moved file.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn moved(&self, id: &str, to: &str, from: &str) -> Result<DriveFile, ActionError> {
        let path = format!(
            "/drive/v3/files/{}?addParents={}&removeParents={}&fields={FIELDS}",
            encode(id),
            encode(to),
            encode(from)
        );
        Ok(file_of(&self.json(
            HttpMethod::Patch,
            &path,
            Some(json!({})),
        )?))
    }

    /// Shares a file with `email` as `role`, sending no email.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    /// - `email`: who gets it.
    /// - `role`: `reader`, `commenter` or `writer`.
    ///
    /// # Returns
    ///
    /// The permission id: the one already there for `email`, when there is one.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn share(&self, id: &str, email: &str, role: &str) -> Result<String, ActionError> {
        let list = format!(
            "/drive/v3/files/{}/permissions?fields=permissions(id,emailAddress)",
            encode(id)
        );
        let existing = self.json(HttpMethod::Get, &list, None)?;
        let found = existing
            .get("permissions")
            .and_then(Value::as_array)
            .and_then(|permissions| {
                permissions.iter().find(|permission| {
                    permission
                        .get("emailAddress")
                        .and_then(Value::as_str)
                        .is_some_and(|address| address.eq_ignore_ascii_case(email))
                })
            })
            .and_then(|permission| permission.get("id"))
            .and_then(Value::as_str);
        if let Some(permission) = found {
            return Ok(permission.to_string());
        }
        let path = format!(
            "/drive/v3/files/{}/permissions?sendNotificationEmail=false&fields=id",
            encode(id)
        );
        let body = json!({ "type": "user", "role": role, "emailAddress": email });
        Ok(file_of(&self.json(HttpMethod::Post, &path, Some(body))?).id)
    }

    /// Takes a share back.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    /// - `permission`: the permission id.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn unshare(&self, id: &str, permission: &str) -> Result<(), ActionError> {
        let path = format!(
            "/drive/v3/files/{}/permissions/{}",
            encode(id),
            encode(permission)
        );
        self.json(HttpMethod::Delete, &path, None).map(|_| ())
    }

    /// Moves a file to the bin, or back out of it.
    ///
    /// # Parameters
    ///
    /// - `id`: the file id.
    /// - `trashed`: `true` for the bin, `false` to restore.
    ///
    /// # Returns
    ///
    /// The file.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn set_trashed(&self, id: &str, trashed: bool) -> Result<DriveFile, ActionError> {
        let path = format!("/drive/v3/files/{}?fields={FIELDS}", encode(id));
        Ok(file_of(&self.json(
            HttpMethod::Patch,
            &path,
            Some(json!({ "trashed": trashed })),
        )?))
    }

    /// One page of the files not in the bin (folders left out), the most recently changed first.
    /// Read only. Folder names are not filled in here.
    ///
    /// # Parameters
    ///
    /// - `page_token`: the page to read, or `None` for the first.
    /// - `before`: only files changed before this time (RFC 3339), when given.
    /// - `size`: how many files at most.
    ///
    /// # Returns
    ///
    /// The page.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn history_page(
        &self,
        page_token: Option<&str>,
        before: Option<&str>,
        size: usize,
    ) -> Result<HistoryPage, ActionError> {
        let mut query = format!("trashed = false and mimeType != '{FOLDER}'");
        if let Some(before) = before {
            query.push_str(&format!(" and modifiedTime < {}", quoted(before)));
        }
        let mut path = format!(
            "/drive/v3/files?q={}&orderBy=modifiedTime%20desc&pageSize={size}&fields={}",
            encode(&query),
            encode(HISTORY_FIELDS)
        );
        if let Some(page_token) = page_token {
            path.push_str(&format!("&pageToken={}", encode(page_token)));
        }
        let reply = self.json(HttpMethod::Get, &path, None)?;
        Ok(HistoryPage {
            files: reply
                .get("files")
                .and_then(Value::as_array)
                .map(|files| files.iter().map(history_file_of).collect())
                .unwrap_or_default(),
            next_page_token: reply
                .get("nextPageToken")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
    }
}
