# daygic-plugin-contract

The contract between daygic and its plugins (ADR 0022 in daygic).

- `wit/daygic-plugin.wit`: the calls. The host calls `plugin`, and the plugin may call `host`.
- `schemas/capabilities/<name>.schema.json`: the payload of each standard capability. The host checks each payload against it, and the night run asks the model for output that matches it.
- `schemas/plugin-manifest.schema.json`: the `plugin.json` of each package.

The Rust types in `src/` are generated from the schemas with `typify`. Change a schema, never a generated type.

A change that breaks old payloads gets a new `x-daygic.version` in the schema. A change that breaks the WIT world gets a new major version of `daygic:plugin`.
