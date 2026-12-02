# daygic-plugin-sdk

The Rust guest crate for daygic plugins (ADR 0022 in daygic).

1. Make a `cdylib` crate and add `daygic-plugin-sdk`.
2. Implement `daygic_plugin_sdk::world::Guest` on a struct.
3. Call `daygic_plugin_sdk::world::export_plugin!(MyPlugin);` once, in `lib.rs`.
4. Build with `cargo build --target wasm32-wasip2 --release`. The result is a WebAssembly component.

Send HTTP with `daygic_plugin_sdk::http::WasiHttp`, and read replies with `read_reply`. The host adds the sign-in header, so a plugin never holds a token.

Plugin logic takes `&impl HttpSend`, so native tests can pass `testing::FakeHttp` (feature `testing`). Host calls such as `host::settings_json()` work only inside daygic: call them in the handler, not in tested code.
