//! Who may call a capability (daygic ADR 0044, section 8). daygic owns the reads that build
//! context. vicagic, the assistant, owns the actions and the lookups. The host refuses a call
//! from an app that does not own the capability.

use serde_json::Value;

use super::capability_schemas_contract::schema_of;

/// The owner of a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CapabilityOwner {
    /// daygic, the context hub: reads that build context, such as history reads.
    Daygic,
    /// vicagic, the assistant: actions through the Outbox, and lookups.
    Vicagic,
}

impl CapabilityOwner {
    /// The name in a schema or a manifest: `daygic` or `vicagic`.
    ///
    /// # Returns
    ///
    /// The owner's name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Daygic => "daygic",
            Self::Vicagic => "vicagic",
        }
    }

    /// Reads an owner's name.
    ///
    /// # Parameters
    ///
    /// - `text`: `daygic` or `vicagic`.
    ///
    /// # Returns
    ///
    /// The owner, or `None` for any other text.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "daygic" => Some(Self::Daygic),
            "vicagic" => Some(Self::Vicagic),
            _ => None,
        }
    }
}

/// The owner of a standard capability, from `x-daygic.owner` in its schema.
///
/// # Parameters
///
/// - `capability`: the dotted name, such as `tasks.create`.
///
/// # Returns
///
/// The owner, or `None` when `capability` is not a standard capability.
pub fn standard_owner(capability: &str) -> Option<CapabilityOwner> {
    let schema: Value = serde_json::from_str(schema_of(capability)?).ok()?;
    CapabilityOwner::parse(schema["x-daygic"]["owner"].as_str()?)
}

/// The owner of a plugin's own capability, from `own_capabilities.<name>.owner` in its
/// `plugin.json`.
///
/// # Parameters
///
/// - `manifest`: the `plugin.json` content as JSON.
/// - `capability`: the capability's full name, such as `google-drive.history.read`.
///
/// # Returns
///
/// The owner, or `None` when the manifest does not declare the capability or gives it no
/// owner (a package made before owners existed).
pub fn own_capability_owner(manifest: &Value, capability: &str) -> Option<CapabilityOwner> {
    CapabilityOwner::parse(manifest["own_capabilities"][capability]["owner"].as_str()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::STANDARD_CAPABILITIES;
    use serde_json::json;

    #[test]
    fn every_standard_capability_has_an_owner() {
        for (name, _) in STANDARD_CAPABILITIES {
            assert!(standard_owner(name).is_some(), "{name}");
        }
        assert_eq!(standard_owner("tasks.create"), Some(CapabilityOwner::Vicagic));
        assert_eq!(standard_owner("tasks.delete"), None);
    }

    #[test]
    fn reads_the_owner_of_an_own_capability() {
        let manifest = json!({
            "own_capabilities": {
                "google-drive.history.read": { "kind": "query", "owner": "daygic", "payload_schema": {} },
                "google-drive.old.read": { "kind": "query", "payload_schema": {} }
            }
        });
        assert_eq!(
            own_capability_owner(&manifest, "google-drive.history.read"),
            Some(CapabilityOwner::Daygic)
        );
        assert_eq!(own_capability_owner(&manifest, "google-drive.old.read"), None);
        assert_eq!(own_capability_owner(&manifest, "google-drive.none.read"), None);
    }

    #[test]
    fn names_go_both_ways() {
        for owner in [CapabilityOwner::Daygic, CapabilityOwner::Vicagic] {
            assert_eq!(CapabilityOwner::parse(owner.as_str()), Some(owner));
        }
        assert_eq!(CapabilityOwner::parse("host"), None);
    }
}
