//! The Rust bindings generated from `daygic-plugin-contract/wit/daygic-plugin.wit`.

wit_bindgen::generate!({
    path: "../plugin-contract/wit",
    world: "daygic-plugin",
    additional_derives: [PartialEq, Eq],
    pub_export_macro: true,
    export_macro_name: "export_plugin",
    default_bindings_module: "daygic_plugin_sdk::world::plugin_world_contract",
});
