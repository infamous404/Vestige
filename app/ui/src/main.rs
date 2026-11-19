//! Vestige UI entry point (Leptos, client-side rendered, runs inside the Tauri webview).

// Leptos `#[component]` generates `pub` props structs inside private modules.
#![allow(unreachable_pub)]

mod app;
mod components;
mod display;
mod i18n;
mod icons;
mod ipc;
mod pages;

// Used only by the browser preview of development builds (`ipc::preview_practices`); release
// builds leave it out, so its data is not in the shipped WebAssembly.
#[cfg(not(debug_assertions))]
use vestige_practices as _;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
