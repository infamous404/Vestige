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

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
