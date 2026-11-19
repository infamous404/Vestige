//! Tauri's build step, plus one thing for the tests on Windows.
//!
//! Tauri needs version 6 of the Windows common controls, which a program asks for in its
//! manifest. `tauri-build` embeds that manifest in the app, but not in the test programs, which
//! then fail to start (`STATUS_ENTRYPOINT_NOT_FOUND`) as soon as a test uses Tauri's mock
//! runtime (`src/flow_tests.rs`). So in development builds the same manifest is passed to the
//! linker instead, which covers the app and its tests alike. Release builds are unchanged.

fn main() {
    // `tauri-build` embeds the app icon (Windows resource, window icon) but does not ask Cargo
    // to run again when the icon files change, so a cached build kept the old icon. Rerun on
    // any change in the icons folder.
    println!("cargo:rerun-if-changed=icons");
    let windows_msvc = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let debug = std::env::var("PROFILE").as_deref() == Ok("debug");
    if windows_msvc && debug {
        let manifest =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("windows-test-manifest.xml");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
        let attributes = tauri_build::Attributes::new()
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
        if let Err(err) = tauri_build::try_build(attributes) {
            panic!("tauri-build failed: {err:#}");
        }
    } else {
        tauri_build::build();
    }
}
