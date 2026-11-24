Raw FFI bindings for the jorisvink library. You are probably looking for the safe library, **[libkyrka](https://crates.io/crates/libkyrka)**.

By default, this crate builds the `libkyrka` source in the
`libkyrka-sys/libkyrka` Git submodule with the `cc` crate. Initialize the
submodule when cloning the repository (for example, with
`git clone --recurse-submodules`). The default crypto backend is vendored
libsodium.

To use an already installed native library instead, disable default features
and enable `installed`:

```toml
libkyrka-sys = { version = "0.1", default-features = false, features = ["installed"] }
```

The installed library must be discoverable through `pkg-config`. The
`bindgen` feature regenerates bindings from the selected native library's
headers; without it, the crate uses its checked-in bindings.