# daygic-plugin-sdk

The Rust guest crate for daygic plugins (ADR 0037 in daygic).

`wit/daygic-plugin.wit` is the WIT world `daygic:plugin`: the calls between daygic and a plugin. Plugins in other languages use this file directly.

1. Make a library crate and add `daygic-plugin-sdk`.
2. Implement `daygic_plugin_sdk::world::Guest` on a struct.
3. Call `daygic_plugin_sdk::world::export_plugin!(MyPlugin);` once, in `lib.rs`.
4. Build with `cargo rustc --lib --crate-type cdylib --target wasm32-wasip2 --release`. The result is a WebAssembly component. Keep the crate a plain library natively: a native `cdylib` exports the WIT names, which the Linux linker refuses.

Send HTTP with `daygic_plugin_sdk::http::WasiHttp`, and read replies with `read_reply`. The host adds the sign-in header, so a plugin never holds a token.

The host gives the person's time zone with `host::time_zone()`, an IANA name: local times in payloads are in that zone.

A plugin that speaks another protocol over TLS (IMAP, SMTP) opens a connection with `tls::connect_tls(host, port)`. It gets a `Read + Write` stream; the host checks the certificate and allows only the manifest's `sockets`. A socket `{<setting>}:<port>` takes its host from a string setting the person types, such as an IMAP server on their own domain.

Plugin logic takes `&impl HttpSend`, so native tests can pass `testing::FakeHttp` (feature `testing`). Host calls such as `host::settings_json()` work only inside daygic: call them in the handler, not in tested code.
