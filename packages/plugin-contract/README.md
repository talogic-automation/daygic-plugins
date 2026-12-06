# daygic-plugin-contract

The contract between daygic and its plugins (ADR 0037 in daygic).

- The calls are the WIT world in `packages/plugin-sdk/wit/daygic-plugin.wit`. It lives in the SDK crate, which compiles it, so the crate can be published.
- `schemas/capabilities/<name>.schema.json`: the payload of each standard capability. The host checks each payload against it, and the night run asks the model for output that matches it.
- `schemas/plugin-manifest.schema.json`: the `plugin.json` of each package.
- `schemas/channel-index.schema.json`: the `index.json` of a channel. The talogic channel is `channel/index.json` at the root of this repository.

The Rust types in `src/` are generated from the schemas with `typify`. Change a schema, never a generated type. The types do not check every rule of a schema, so the `validate` feature (on by default) adds `validate_manifest` and `validate_channel_index`, which check the JSON against the schema itself, and the `signature` module: `verify_signed_index` and `verify_package`, the checks daygic runs before it trusts a channel or installs a plugin.

Each capability has an owner, `x-daygic.owner` in its schema or `owner` in a plugin's `own_capabilities`: `daygic` for reads that build context, `vicagic` for actions and lookups (daygic ADR 0044). daygic refuses a call from an app that does not own the capability. `check_owners` makes the owner required for a new package, and the channel tool packs nothing without it. A change that breaks old payloads gets a new `x-daygic.version` in the schema. A change that breaks the WIT world gets a new major version of `daygic:plugin`.
