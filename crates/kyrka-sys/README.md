Raw FFI bindings for the jorisvink library. You are probably looking for the safe library, **[kyrka](https://crates.io/crates/kyrka)**.

## Features

`kyrka-sys` supports two build modes and multiple crypto backends.

Feature flags:

* `build-from-source`: Build libkyrka from source and link to it. Not compatible with `installed` feature.
* `installed`: Source libkyrka from system.
* `libsodium-vendored`: `build-from-source` with vendored libsodium (via `libsodium-sys-stable` crate).
* `libsodium`: `build-from-source` with system libsodium found through `pkg-config`.
* `mbedtls-vendored`: `build-from-source` with vendored mbedTLS (via `mbedtls-sys-auto` crate) and vendored libsodium.
* `mbedtls`: `build-from-source` with system mbedTLS and system libsodium found through `pkg-config`.
* `bindgen`: Generate bindings at build time instead of using the pre-generated `src/bindings.rs`.
Default is `libsodium-vendored`