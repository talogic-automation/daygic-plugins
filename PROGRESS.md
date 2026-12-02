# Progress

## Done

- 2026-12-02 Workspace (smith, Rust 1.99.1 with `wasm32-wasip2`, vertical slices, GitHub CI).
- 2026-12-02 `packages/plugin-contract`: the JSON Schemas of `tasks.create`, `tasks.complete` and `plugin.json`, and the Rust types generated from them with typify.
- 2026-12-02 `packages/plugin-sdk`: the WIT world `daygic:plugin@0.1.0` (`wit/`, in the SDK so the crate can be published), its bindings, `world::export_plugin!`, HTTP through the host (`WasiHttp`, `read_reply`), and `testing::FakeHttp` for native tests.
- 2026-12-02 `apps/google-tasks`: the Google Tasks plugin moved from daygic (`apps/desktop/src-tauri/src/features/google_tasks`) as a WebAssembly component (`smith run build-component -p google-tasks`). Create with the idempotency marker, complete, undo, preview, and `google-tasks.lists.read` for the default list setting.
- 2026-12-02 Sign-in for any platform: auth kinds `none`, `oauth2-pkce` (preset or own URLs and client), `api-key`, `basic`; `inject` for the header; `expose_to_plugin` and `host.credential()` for IMAP and request signing; `validate_manifest` checks `plugin.json` against its schema.
- 2026-12-02 The talogic channel: `channel/index.json` lists Google Tasks (not released yet: no package), checked by `validate_channel_index` and against each plugin's `plugin.json`. daygic reads it from `https://raw.githubusercontent.com/talogic-automation/daygic-plugins/main/channel/index.json`.

- 2026-12-02 First crates.io release prepared: MIT licence file, repository metadata, and `smith ci pack` fixed (the app's path dependencies carried a version, which broke `cargo package` when smith packed both crates at once). `CARGO_REGISTRY_TOKEN` is a repository secret.

- 2026-12-02 `apps/google-calendar`: Google Calendar as a component. `calendar.event.create` (key in the private properties, `sendUpdates=none`, guests only from the Outbox edit, preview with a clash warning) and the query `calendar.freebusy.read`. The host gives the time zone (`host.time-zone()`); the plugin converts with chrono-tz. Schemas for both capabilities; the channel lists it.

- 2026-12-02 `apps/gmail-drafts`: Gmail drafts as a component. `email.draft.create` with the compose scope only: plain UTF-8 RFC 2822, no header injection, the key in `X-Daygic-Key`, the key-to-draft map in the plugin's own host store (`kv-get`/`kv-set`) plus a check of the newest 10 drafts; undo deletes (a gone draft is fine); never sends. Schema for the capability; the channel lists it.

- 2026-12-02 `apps/google-contacts`: Google Contacts as a component. The query `contacts.lookup` (every match, none picked, nothing kept) with `contacts.readonly`; `contacts.create` only when the setting `addContacts` is on, whose write scope the manifest declares in the new `optional_scopes`. The key in the contact's client data and the plugin's host store; undo deletes. Schemas for both; the channel lists it.

- 2026-12-02 `apps/google-drive`: Google Drive as a component. The queries `drive.search` and `drive.read` (nothing kept) and the own query `google-drive.history.read` for daygic's Read my history; the actions create (key in `appProperties`, multipart upload), update (text files only; line diff in the preview; undo puts back the revision), move (from and to), share (no email; undo takes it back) and trash (restorable). Never delete. The SDK now sends text bodies and reads text replies (`TextBody`, `read_text_reply`).

- 2026-12-02 `apps/email-account`: the email account as a component, read only, for Read my history. The WIT world imports `tls`: the host opens the TLS connection, checks the certificate and allows only the manifest's `sockets` (the known providers on 993); `tls::connect_tls` wraps it as a `Read + Write` stream. The IMAP code moved from daygic almost unchanged. The `basic` sign-in exposes the address and app password to the plugin. Queries `email-account.mail.read` (a page of the Inbox or Sent, with a cursor) and `email-account.provider.read`; `connect` checks the login.

- 2026-12-02 `apps/channel-tool`: keygen, pack (a signed `<id>-<version>.daygic-plugin`: plugin.json with the release version, the component, an Ed25519 signature over the SHA-256 of both), set-package, sign-index and verify. Each plugin app releases with smith (`<app>@<version>`, a GitHub Release with its package from `smith ci assets`). The `channel` workflow publishes the signed index, the public key and the schemas on GitHub Pages after each ci run on main. The public key is `channel/keys/talogic.pub`; the private key is only the `CHANNEL_SIGNING_KEY` secret.

## Remaining

- daygic: the wasm runtime and the plugin host (ADR 0037, migration step 1), then load this component in place of the native Google Tasks slice.
- The tests of sign-in, token refresh and revoke stay in daygic: the host owns them now.
- daygic: read the channel from GitHub Pages, check `index.json.sig` against the talogic public key, and check each package before install.
- Email account: a custom domain (`imap.<domain>`) is not in the static `sockets` list. Let the manifest take a socket from a setting, shown at consent, then allow it.

## Key decisions

- WIT for the calls, JSON Schema for the data in them (ADR 0037 in daygic).
- The host signs in and adds the token to each request; a plugin never holds a token. The host also retries once after a 401, so a 401 in a plugin is permanent.
- A plugin's logic takes `&impl HttpSend`; only the handler calls the host (`settings_json`), so native tests run without daygic.
- One sign-in engine in the host, described by the manifest; no connector per platform. A plugin reads a credential only with `expose_to_plugin`, and the install screen warns about it.
- typify types do not check every schema rule (`minItems`), so the host and the channel tool run `validate_manifest`. Plugins build the contract without the `validate` feature.
- The contract and the SDK are published on crates.io from `main` by `smith ci release`. Apps never carry a `version` on their path dependencies.
- `wit-bindgen` and `waki` need no `cargo-component` and no WASI WIT files in the repository.
