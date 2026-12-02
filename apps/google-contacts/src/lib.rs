//! The Google Contacts plugin for daygic (ADR 0018 and ADR 0037 in daygic): the query
//! `contacts.lookup` at action time (every match shown, none picked, nothing kept) and, only
//! when the person turns on "add contacts", `contacts.create`. The host signs in with Google,
//! asks for the write scope only with that setting, and adds the token to each request.

mod features;
mod integrations;

use features::GoogleContactsPlugin;

daygic_plugin_sdk::world::export_plugin!(GoogleContactsPlugin);
