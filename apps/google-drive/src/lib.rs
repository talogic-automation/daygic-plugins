//! The Google Drive plugin for daygic (ADR 0019, ADR 0036 and ADR 0037 in daygic): search and
//! read on demand, with nothing kept; save, change, move, share and bin files only as Outbox
//! actions, each with a clear preview and an undo; never delete. It also answers "Read my
//! history" pages. The host signs in with Google and adds the token to each request.

mod features;
mod integrations;

use features::GoogleDrivePlugin;

daygic_plugin_sdk::world::export_plugin!(GoogleDrivePlugin);
