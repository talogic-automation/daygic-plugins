//! The Gmail drafts plugin for daygic (ADR 0017 and ADR 0037 in daygic): `email.draft.create`
//! only, with the compose scope only. It saves drafts in the person's Gmail; it never sends and
//! never reads mail. The host signs in with Google and adds the token to each request; a key
//! header and the plugin's own store keep a retry from saving a second draft.

mod features;
mod integrations;

use features::GmailDraftsPlugin;

daygic_plugin_sdk::world::export_plugin!(GmailDraftsPlugin);
