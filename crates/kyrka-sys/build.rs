use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    #[cfg(all(feature = "installed", feature = "build-from-source"))]
    compile_error!(
        "Features 'installed' and 'build-from-source' cannot be enabled simultaneously."
    );

    #[cfg(all(
        not(feature = "libsodium"),
        not(feature = "libsodium-vendored"),
        not(feature = "mbedtls"),
        not(feature = "mbedtls-vendored"),
        feature = "build-from-source"
    ))]
    compile_error!(
        "Feature 'build-from-source' requires either 'libsodium', 'libsodium-vendored', 'mbedtls', or 'mbedtls-vendored' to be enabled."
    );

    #[cfg(all(not(feature = "installed"), not(feature = "build-from-source")))]
    compile_error!("Either 'installed' or 'build-from-source' feature must be enabled.");

    #[cfg(all(feature = "libsodium", feature = "libsodium-vendored"))]
    compile_error!(
        "Features 'libsodium' and 'libsodium-vendored' cannot be enabled simultaneously."
    );

    #[cfg(all(feature = "mbedtls", feature = "mbedtls-vendored"))]
    compile_error!("Features 'mbedtls' and 'mbedtls-vendored' cannot be enabled simultaneously.");

    #[cfg(any(
        all(feature = "libsodium", feature = "mbedtls"),
        all(feature = "libsodium", feature = "mbedtls-vendored"),
        all(feature = "libsodium-vendored", feature = "mbedtls"),
        all(feature = "libsodium-vendored", feature = "mbedtls-vendored"),
    ))]
    compile_error!("Features for libsodium and mbedtls cannot be enabled simultaneously.");

    println!("cargo:rerun-if-env-changed=DOCS_RS");
    if env::var_os("DOCS_RS").is_some() {
        #[cfg(feature = "bindgen")]
        {
            let out =
                PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set")).join("bindings.rs");
            fs::copy("src/bindings.rs", out)
                .expect("Failed to copy pre-generated bindings for docs.rs");
        }
        return;
    }

    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CFLAGS");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");

    #[cfg(feature = "installed")]
    {
        let library = pkg_config::Config::new()
            .probe("libkyrka")
            .unwrap_or_else(|error| {
                panic!(
                    "Failed to find libkyrka via pkg-config: {error}\n\n\
Build and install libkyrka first, or enable the 'build-from-source' feature."
                );
            });

        #[cfg(feature = "bindgen")]
        generate_bindings(
            &PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set")).join("bindings.rs"),
            find_header(&library.include_paths),
            &library.include_paths,
        );
    }

    #[cfg(feature = "build-from-source")]
    {
        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
        #[cfg(feature = "bindgen")]
        let (source_dir, include_paths) = build_from_source(&out_dir);
        #[cfg(not(feature = "bindgen"))]
        let _ = build_from_source(&out_dir);

        #[cfg(feature = "bindgen")]
        generate_bindings(
            &out_dir.join("bindings.rs"),
            source_dir.join("include/libkyrka/libkyrka.h"),
            &include_paths,
        );
    }
}

#[cfg(feature = "build-from-source")]
fn build_from_source(out_dir: &Path) -> (PathBuf, Vec<PathBuf>) {
    let source_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"))
            .join("libkyrka");
    if !source_dir.join("Makefile").is_file() {
        panic!(
            "The libkyrka source submodule is missing at {}. \
Initialize it with `git submodule update --init --recursive`.",
            source_dir.display()
        );
    }

    println!("cargo:rerun-if-changed=libkyrka");
    let mut include_paths = vec![
        source_dir.join("include/libkyrka"),
        source_dir.join("nyfe/include"),
        source_dir.join("mlkem1024/src"),
    ];

    #[allow(unused_mut)]
    let mut system_link_paths: Vec<PathBuf> = Vec::new();
    #[allow(unused_mut)]
    let mut system_libraries: Vec<String> = Vec::new();
    let mut build = cc::Build::new();
    build
        .include(&include_paths[0])
        .include(&include_paths[1])
        .include(&include_paths[2])
        .define("NYFE_LIBRARY_ONLY", "1")
        .define("KYBER_K", "4")
        .flag_if_supported("-std=c99")
        .flag_if_supported("-fno-common")
        .opt_level(2)
        .pic(true);

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        build.flag("/FIstdio.h");
    } else {
        build.flag("-include").flag("stdio.h");
    }

    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("linux") => {
            build
                .define("PLATFORM_LINUX", None)
                .define("_GNU_SOURCE", "1")
                .define("_FORTIFY_SOURCE", "2");
        }
        Ok("macos") => {
            build.define("PLATFORM_DARWIN", None);
        }
        Ok("ios") => {
            build
                .define("PLATFORM_IOS", None)
                .define("NYFE_PLATFORM_IOS", None);
        }
        Ok("openbsd") => {
            build.define("PLATFORM_OPENBSD", None);
        }
        Ok("windows") => {
            build
                .define("PLATFORM_WINDOWS", None)
                .define("NYFE_PLATFORM_WINDOWS", None);
        }
        _ => {}
    }

    let source_files = vec![
        "kyrka.c",
        "cathedral.c",
        "kdf.c",
        "key.c",
        "heaven.c",
        "offer.c",
        "shroud.c",
        "packet.c",
        "purgatory.c",
        "mlkem1024_ref.c",
        "nyfe_random.c",
    ];

    for file in source_files {
        build.file(source_dir.join("src").join(file));
    }

    for file in [
        "agelas.c",
        "file.c",
        "keccak1600.c",
        "kmac256.c",
        "mem.c",
        "passphrase.c",
        "sha3.c",
        "random.c",
        "utils.c",
    ] {
        build.file(source_dir.join("nyfe/src").join(file));
    }

    for file in [
        "cbd.c",
        "fips202.c",
        "indcpa.c",
        "kem.c",
        "ntt.c",
        "poly.c",
        "polyvec.c",
        "reduce.c",
        "symmetric-shake.c",
        "verify.c",
    ] {
        build.file(source_dir.join("mlkem1024/src").join(file));
    }

    let version = fs::read_to_string(source_dir.join("RELEASE"))
        .expect("Failed to read the libkyrka RELEASE file");
    let version = version.trim();
    assert!(
        !version.is_empty()
            && version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte)),
        "Invalid libkyrka release version"
    );
    let version_source = out_dir.join("libkyrka-version.c");
    fs::write(
        &version_source,
        format!(
            "const char *kyrka_build_rev = \"{version}\";\n\
             const char *kyrka_build_date = \"rust-build\";\n"
        ),
    )
    .expect("Failed to write libkyrka version source");
    build.file(version_source);

    #[cfg(feature = "libsodium")]
    {
        let library = pkg_config::Config::new()
            .cargo_metadata(false)
            .probe("libsodium")
            .expect("Failed to find system libsodium via pkg-config");
        include_paths.extend(library.include_paths);
        system_link_paths.extend(library.link_paths);
        system_libraries.extend(library.libs);
    }

    #[cfg(feature = "libsodium-vendored")]
    {
        let include_dir = env::var_os("DEP_SODIUM_INCLUDE")
            .expect("libsodium-sys-stable did not provide its include directory");
        include_paths.push(PathBuf::from(include_dir));
    }

    #[cfg(feature = "mbedtls")]
    {
        let sodium = pkg_config::Config::new()
            .cargo_metadata(false)
            .probe("libsodium")
            .expect("Failed to find system libsodium via pkg-config");
        include_paths.extend(sodium.include_paths);
        system_link_paths.extend(sodium.link_paths);
        system_libraries.extend(sodium.libs);

        let mbedtls = pkg_config::Config::new()
            .cargo_metadata(false)
            .probe("mbedtls")
            .expect("Failed to find system mbedtls via pkg-config");
        include_paths.extend(mbedtls.include_paths);
        system_link_paths.extend(mbedtls.link_paths);
        system_libraries.extend(mbedtls.libs);
    }

    #[cfg(feature = "mbedtls-vendored")]
    {
        let sodium_include = env::var_os("DEP_SODIUM_INCLUDE")
            .expect("libsodium-sys-stable did not provide its include directory");
        include_paths.push(PathBuf::from(sodium_include));
        let mbedtls_include = env::var_os("DEP_MBEDTLS_INCLUDE")
            .expect("mbedtls-sys-auto did not provide its include directory");
        include_paths.push(PathBuf::from(mbedtls_include));
    }

    if cfg!(any(feature = "mbedtls", feature = "mbedtls-vendored")) {
        build
            .file(source_dir.join("src/mbedtls_aes_gcm.c"))
            .file(source_dir.join("src/mbedtls_x25519.c"))
            .file(source_dir.join("src/libsodium_ed25519.c"));
    } else {
        build
            .file(source_dir.join("src/libsodium_aes_gcm.c"))
            .file(source_dir.join("src/libsodium_x25519.c"))
            .file(source_dir.join("src/libsodium_ed25519.c"));
    }

    for include_path in &include_paths {
        build.include(include_path);
    }
    build.compile("kyrka");

    for path in system_link_paths {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    for library in system_libraries {
        println!("cargo:rustc-link-lib={library}");
    }

    #[cfg(feature = "libsodium-vendored")]
    println!("cargo:rustc-link-lib=static=sodium");
    #[cfg(feature = "mbedtls-vendored")]
    println!("cargo:rustc-link-lib=static=mbedcrypto");

    (source_dir, include_paths)
}

#[cfg(feature = "bindgen")]
fn generate_bindings(out: &Path, header: PathBuf, include_paths: &[PathBuf]) {
    let mut builder = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .allowlist_function("kyrka_.*")
        .allowlist_type("kyrka.*|KYRKA")
        .allowlist_var("KYRKA_.*")
        .generate_comments(true);

    for path in include_paths {
        builder = builder.clang_arg(format!("-I{}", path.display()));
    }

    builder
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Failed to generate libkyrka bindings")
        .write_to_file(out)
        .expect("Failed to write bindings");
}

#[cfg(feature = "bindgen")]
fn find_header(include_paths: &[PathBuf]) -> PathBuf {
    include_paths
        .iter()
        .flat_map(|dir| [dir.join("libkyrka/libkyrka.h"), dir.join("libkyrka.h")])
        .find(|path| path.exists())
        .unwrap_or_else(|| {
            panic!(
                "pkg-config found libkyrka, but the libkyrka.h header was not found. \
Reinstall libkyrka with its development headers."
            )
        })
}
