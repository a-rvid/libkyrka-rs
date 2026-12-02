#![no_std]

#[cfg(any(feature = "bindgen", target_os = "windows"))]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(not(any(feature = "bindgen", target_os = "windows")))]
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bindings.rs"));

#[cfg(test)]
mod tests {
    #[cfg(target_os = "windows")]
    const _: () = assert!(core::mem::size_of::<crate::u_int64_t>() == 8);

    #[test]
    fn version() {
        let version: *const core::ffi::c_char = unsafe { crate::kyrka_version() };
        let version_str = unsafe { core::ffi::CStr::from_ptr(version) }
            .to_str()
            .expect("Failed to convert kyrka_version to &str");
        assert!(
            !version_str.is_empty(),
            "kyrka_version returned an empty string"
        );
    }
}
