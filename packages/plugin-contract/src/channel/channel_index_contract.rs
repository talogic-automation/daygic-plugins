//! The `index.json` of a channel, generated from `schemas/channel-index.schema.json`.

typify::import_types!(schema = "schemas/channel-index.schema.json");

/// The JSON Schema of a channel's `index.json`.
pub const CHANNEL_INDEX_SCHEMA: &str = include_str!("../../schemas/channel-index.schema.json");
