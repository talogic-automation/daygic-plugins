//! The Google Calendar plugin for daygic (ADR 0016 and ADR 0037 in daygic):
//! `calendar.event.create` and the query `calendar.freebusy.read` in the person's own Google
//! Calendar. It never sends an invitation. The host signs in with Google and adds the token to
//! each request; a key in each event's private properties keeps a retry from making a second
//! event.

mod features;
mod integrations;

use features::GoogleCalendarPlugin;

daygic_plugin_sdk::world::export_plugin!(GoogleCalendarPlugin);
