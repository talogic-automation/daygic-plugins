//! The channel index (`index.json`): its JSON Schema, the type generated from it, and (with the
//! `validate` feature) the check against the schema itself.

mod channel_index_contract;
#[cfg(feature = "validate")]
mod channel_index_validator;

pub use channel_index_contract::{
    ChannelIndex, ChannelPackage, ChannelPlugin, ChannelVersion, ChannelVersionAuthKind,
    CHANNEL_INDEX_SCHEMA,
};
#[cfg(feature = "validate")]
pub use channel_index_validator::validate_channel_index;
