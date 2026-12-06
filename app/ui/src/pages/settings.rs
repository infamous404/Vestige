//! Settings: appearance, language, privacy facts, modes, data sources, the PDF export, and
//! "Your data" (what is kept, for how long, and "Delete all my data").

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_i18n::Locale;
use vestige_ipc::Theme;

use crate::app::{Errors, StatusCtx, ThemeCtx};
use crate::components::{PageFrame, SectionTabs};
use crate::display::{AdvancedOnly, AdvancedOrWhileOn, DisplaySwitch};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon, icon_with_class};
use crate::ipc;

/// The page's sections. The same four in both views, never empty: settings that change what is
/// sent or read sit under Privacy and data (visible in Simple while they are on).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    General,
    Privacy,
    Reports,
    About,
}

#[component]
pub(crate) fn Settings() -> impl IntoView {
    let tr = use_tr();
    let tab = RwSignal::new(Tab::General);
    let ThemeCtx(theme) = expect_context::<ThemeCtx>();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let errors = Errors::get();

    let set_theme = move |next: Theme| {
        theme.set(next);
        spawn_local(async move {
            if ipc::set_theme(next).await.is_err() {
                errors.save_failed();
            }
        });
    };
    let set_locale = move |next: Locale| {
        tr.locale.set(next);
        spawn_local(async move {
            if ipc::set_locale(next.tag()).await.is_err() {
                errors.save_failed();
            }
        });
    };
    let theme_button = move |value: Theme, key: &'static str| {
        view! {
            <button
                type="button"
                class="seg-btn"
                class:active=move || theme.get() == value
                aria-pressed=move || (theme.get() == value).to_string()
                on:click=move |_| set_theme(value)
            >
                {move || tr.t(key)}
            </button>
        }
    };
    let locale_button = move |value: Locale, key: &'static str| {
        view! {
            <button
                type="button"
                class="seg-btn"
                class:active=move || tr.locale.get() == value
                aria-pressed=move || (tr.locale.get() == value).to_string()
                lang=value.tag()
                on:click=move |_| set_locale(value)
            >
                {move || tr.t(key)}
            </button>
        }
    };
    let cipher = move || {
        status
            .get()
            .and_then(|s| s.cipher_version)
            .map_or_else(|| "SQLCipher".to_owned(), |v| format!("SQLCipher {v}"))
    };
    let version = move || status.get().map(|s| s.app_version).unwrap_or_default();
    let toggle = move |which: &'static str, enabled: bool| {
        spawn_local(async move {
            let updated = match which {
                "offline" => ipc::set_offline(enabled).await,
                "host-sites" => ipc::set_username_host_sites(enabled).await,
                "bigger" => ipc::set_bigger_text(enabled).await,
                "computer-remember" => ipc::set_computer_read_on_open(enabled).await,
                "traffic-remember" => ipc::set_traffic_remember(enabled).await,
                _ => ipc::set_demo(enabled).await,
            };
            match updated {
                Ok(new_status) => status.set(Some(new_status)),
                Err(_) => {
                    errors.save_failed();
                    // Redraw the switch from what is really saved: it must not look "on".
                    status.update(|_| ());
                }
            }
        });
    };
    let keep_button = move |days: u32| {
        let on = move || status.get().is_some_and(|s| s.traffic_keep_days == days);
        view! {
            <button
                type="button"
                class="seg-btn"
                class:active=on
                aria-pressed=move || on().to_string()
                on:click=move |_| {
                    spawn_local(async move {
                        match ipc::set_traffic_keep_days(days).await {
                            Ok(new_status) => status.set(Some(new_status)),
                            Err(_) => {
                                errors.save_failed();
                                status.update(|_| ());
                            }
                        }
                    });
                }
            >
                {move || {
                    if days == 0 {
                        tr.t("settings-traffic-keep-off")
                    } else {
                        tr.t_counts("settings-traffic-keep-days", &[("count", u64::from(days))])
                    }
                }}
            </button>
        }
    };
    let switch = move |which: &'static str,
                       title_key: &'static str,
                       help_key: &'static str,
                       is_on: fn(&Option<vestige_ipc::AppStatus>) -> bool| {
        let id = format!("switch-{which}");
        let help_id = format!("switch-{which}-help");
        view! {
            <div class="settings-row">
                <div class="label">
                    <strong id=id.clone()>{move || tr.t(title_key)}</strong>
                    <span id=help_id.clone()>{move || tr.t(help_key)}</span>
                </div>
                <label class="switch">
                    <input
                        type="checkbox"
                        role="switch"
                        aria-labelledby=id
                        aria-describedby=help_id
                        prop:checked=move || status.with(is_on)
                        on:change=move |ev| toggle(which, event_target_checked(&ev))
                    />
                    <span class="switch-track" aria-hidden="true"></span>
                </label>
            </div>
        }
    };

    view! {
        <PageFrame title="nav-settings" purpose="page-purpose-settings">
            <SectionTabs
                current=tab
                tabs=vec![
                    (Tab::General, "settings-tab-general"),
                    (Tab::Privacy, "settings-tab-privacy"),
                    (Tab::Reports, "settings-tab-reports"),
                    (Tab::About, "settings-tab-about"),
                ]
                label="page-sections"
            />
            <Show when=move || tab.get() == Tab::General>
            <section class="card" aria-labelledby="appearance-title">
                <h2 id="appearance-title">{move || tr.t("settings-appearance")}</h2>
                <div class="settings-row">
                    <div class="label">
                        <strong>{move || tr.t("theme-label")}</strong>
                        <span>{move || tr.t("settings-theme-help")}</span>
                    </div>
                    <div class="segmented" role="group" aria-label=move || tr.t("theme-label")>
                        {theme_button(Theme::Dark, "theme-dark")}
                        {theme_button(Theme::Light, "theme-light")}
                    </div>
                </div>
                <div class="settings-row">
                    <div class="label">
                        <strong>{move || tr.t("display-label")}</strong>
                        <span>{move || tr.t("settings-display-help")}</span>
                    </div>
                    <DisplaySwitch />
                </div>
                {switch(
                    "bigger",
                    "settings-bigger-text",
                    "settings-bigger-text-help",
                    |s| s.as_ref().is_some_and(|s| s.bigger_text),
                )}
                <div class="settings-row">
                    <div class="label">
                        <strong>{move || tr.t("lang-label")}</strong>
                        <span>{move || tr.t("settings-language-help")}</span>
                    </div>
                    <div class="segmented" role="group" aria-label=move || tr.t("lang-label")>
                        {locale_button(Locale::FrCa, "lang-fr")}
                        {locale_button(Locale::EnCa, "lang-en")}
                    </div>
                </div>
            </section>
            </Show>
            <Show when=move || tab.get() == Tab::Privacy>
            <section class="card" aria-labelledby="privacy-title">
                <h2 id="privacy-title">{move || tr.t("settings-privacy")}</h2>
                <ul class="facts">
                    <li>
                        {icon(Icon::Lock)}
                        <span>
                            {move || tr.t_strings("settings-encrypted", &[("cipher", cipher())])}
                        </span>
                    </li>
                    <AdvancedOnly>
                        <li>{icon(Icon::Key)} <span>{move || tr.t(keychain_message(status, "settings-key-location"))}</span></li>
                    </AdvancedOnly>
                    <li>{icon(Icon::Shield)} <span>{move || tr.t("settings-no-telemetry")}</span></li>
                </ul>
            </section>

            <section class="card" aria-labelledby="modes-title">
                <h2 id="modes-title">{move || tr.t("settings-modes")}</h2>
                {switch(
                    "offline",
                    "settings-offline",
                    "settings-offline-help",
                    |s| s.as_ref().is_some_and(|s| s.offline),
                )}
                <AdvancedOrWhileOn on=Signal::derive(move || {
                    status.get().is_some_and(|s| s.demo)
                })>
                    {switch(
                        "demo",
                        "settings-demo",
                        "settings-demo-help",
                        |s| s.as_ref().is_some_and(|s| s.demo),
                    )}
                </AdvancedOrWhileOn>
            </section>

            // "Remember my choice" from My computer: visible in Simple while it is on, so it can
            // always be turned off here.
            <AdvancedOrWhileOn on=Signal::derive(move || {
                status.get().is_some_and(|s| s.computer_read_on_open)
            })>
            <section class="card" aria-labelledby="computer-settings-title">
                <h2 id="computer-settings-title">{move || tr.t("simple-nav-computer")}</h2>
                {switch(
                    "computer-remember",
                    "settings-computer-remember",
                    "settings-computer-remember-help",
                    |s| s.as_ref().is_some_and(|s| s.computer_read_on_open),
                )}
            </section>
            </AdvancedOrWhileOn>

            // Traffic opt-ins (docs/design/traffic.md section 3): off by default, visible in
            // Simple while on, so they can always be turned off here.
            <AdvancedOrWhileOn on=Signal::derive(move || {
                status.get().is_some_and(|s| s.traffic_keep_days > 0 || s.traffic_remember)
            })>
            <section class="card" aria-labelledby="traffic-settings-title">
                <h2 id="traffic-settings-title">{move || tr.t("settings-traffic")}</h2>
                <div class="settings-row">
                    <div class="label">
                        <strong id="traffic-keep-title">{move || tr.t("settings-traffic-keep")}</strong>
                        <span>{move || tr.t("settings-traffic-keep-help")}</span>
                    </div>
                    <div
                        class="segmented"
                        role="group"
                        aria-label=move || tr.t("settings-traffic-keep-label")
                    >
                        {[0_u32, 7, 30, 90].map(keep_button)}
                    </div>
                </div>
                {switch(
                    "traffic-remember",
                    "settings-traffic-remember",
                    "settings-traffic-remember-help",
                    |s| s.as_ref().is_some_and(|s| s.traffic_remember),
                )}
                <p class="subtle">{move || tr.t("settings-traffic-remember-note")}</p>
            </section>
            </AdvancedOrWhileOn>
            <AdvancedOnly>
                <CaptureCard />
            </AdvancedOnly>

            <AdvancedOrWhileOn on=Signal::derive(move || {
                status.get().is_some_and(|s| s.username_host_sites)
            })>
            <section class="card" aria-labelledby="username-check-title">
                <h2 id="username-check-title">{move || tr.t("settings-username-check")}</h2>
                {switch(
                    "host-sites",
                    "settings-host-sites",
                    "settings-host-sites-help",
                    |s| s.as_ref().is_some_and(|s| s.username_host_sites),
                )}
                <p class="banner banner-warning" role="note">
                    {icon(Icon::Warning)}
                    <span>
                        {move || {
                            let count = status
                                .get()
                                .map_or(0, |s| u64::from(s.username_host_site_count));
                            tr.t_counts("settings-host-sites-warning", &[("count", count)])
                        }}
                    </span>
                </p>
            </section>
            </AdvancedOrWhileOn>
            <DataCard />
            </Show>
            <Show when=move || tab.get() == Tab::Reports>
                <ExportCard />
            </Show>
            <Show when=move || tab.get() == Tab::About>
            <section class="card" aria-labelledby="sources-title">
                <h2 id="sources-title">{move || tr.t("settings-attribution")}</h2>
                <ul class="facts">
                    <li>{icon(Icon::Globe)} <span>{move || tr.t("attribution-xon")}</span></li>
                    <li>{icon(Icon::Lock)} <span>{move || tr.t("attribution-pwned")}</span></li>
                    <li>{icon(Icon::Profiles)} <span>{move || tr.t("attribution-wmn")}</span></li>
                    <li>{icon(Icon::Link)} <span>{move || tr.t("attribution-dbip")}</span></li>
                </ul>
                <p class="attribution-notice">{move || tr.t("attribution-notice")}</p>
            </section>
            <section class="card" aria-labelledby="about-title">
                <h2 id="about-title">{move || tr.t("settings-about")}</h2>
                <ul class="facts">
                    <li>
                        {icon(Icon::Info)}
                        <span>
                            {move || tr.t_strings("settings-version", &[("version", version())])}
                            " · "
                            {move || tr.t("settings-license")}
                        </span>
                    </li>
                    <li>
                        {icon(Icon::Info)}
                        <span>{move || tr.t("settings-created-by")}</span>
                    </li>
                    <li>
                        {icon_with_class(Icon::Palette, "icon")}
                        <span>{move || tr.t("settings-font-credit")}</span>
                    </li>
                </ul>
            </section>
            </Show>
        </PageFrame>
    }
}

/// Expert mode (docs/design/traffic.md section 13): says whether the person installed a
/// capture library (a file check, nothing loaded) and offers the separate opt-in. Nothing
/// captures yet: the capture code waits for the owner's choice of crate.
#[component]
fn CaptureCard() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let errors = Errors::get();
    let library = RwSignal::new(None);
    spawn_local(async move { library.set(ipc::capture_library().await.ok().flatten()) });
    let found = move || library.get();
    let set = move |enabled: bool| {
        spawn_local(async move {
            match ipc::set_traffic_capture(enabled).await {
                Ok(new_status) => status.set(Some(new_status)),
                Err(_) => {
                    errors.save_failed();
                    status.update(|_| ());
                }
            }
        });
    };
    view! {
        <section class="card" aria-labelledby="capture-title">
            <h2 id="capture-title">{move || tr.t("settings-capture-title")}</h2>
            <p>
                {move || {
                    tr.t(match found() {
                        Some(vestige_core::traffic::CaptureLibrary::Npcap) => "settings-capture-npcap",
                        Some(vestige_core::traffic::CaptureLibrary::Libpcap) => "settings-capture-libpcap",
                        None => "settings-capture-missing",
                    })
                }}
            </p>
            <p class="banner banner-warning" role="note">
                {icon(Icon::Warning)}
                <span>{move || tr.t("settings-capture-notice")}</span>
            </p>
            <div class="settings-row">
                <div class="label">
                    <strong id="switch-capture">{move || tr.t("settings-capture")}</strong>
                    <span id="switch-capture-help">{move || tr.t("settings-capture-help")}</span>
                </div>
                <label class="switch">
                    <input
                        type="checkbox"
                        role="switch"
                        aria-labelledby="switch-capture"
                        aria-describedby="switch-capture-help"
                        prop:disabled=move || found().is_none()
                        prop:checked=move || status.get().is_some_and(|s| s.traffic_capture)
                        on:change=move |ev| set(event_target_checked(&ev))
                    />
                    <span class="switch-track" aria-hidden="true"></span>
                </label>
            </div>
            <p class="subtle">{move || tr.t("settings-capture-admin")}</p>
            <p class="subtle">{move || tr.t("settings-capture-later")}</p>
        </section>
    }
}

/// PDF export: masked by default, written to the Downloads folder, with a clear warning.
#[component]
fn ExportCard() -> impl IntoView {
    let tr = use_tr();
    let advanced = crate::display::use_advanced();
    let full = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let saved = RwSignal::new(None::<String>);
    let failed = RwSignal::new(None::<vestige_ipc::IpcError>);

    let export = move |json: bool| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        failed.set(None);
        saved.set(None);
        let locale = tr.locale.get_untracked();
        let full_details = full.get_untracked();
        spawn_local(async move {
            let result = if json {
                ipc::export_json(full_details).await
            } else {
                ipc::export_pdf(locale.tag(), full_details).await
            };
            match result {
                Ok(done) => saved.set(Some(done.file_name)),
                Err(err) => failed.set(Some(err)),
            }
            busy.set(false);
        });
    };

    view! {
        <section class="card" aria-labelledby="export-title">
            <h2 id="export-title">{move || tr.t("settings-export")}</h2>
            <p>{move || tr.t("settings-export-body")}</p>
            <p class="banner banner-warning" role="note">
                {icon(Icon::Warning)} <span>{move || tr.t("settings-export-warning")}</span>
            </p>
            <label class="checkbox">
                <input
                    type="checkbox"
                    prop:checked=move || full.get()
                    on:change=move |ev| full.set(event_target_checked(&ev))
                />
                <span>{move || tr.t("settings-export-full")}</span>
            </label>
            <div class="btn-row">
                <button
                    type="button"
                    class="btn btn-primary"
                    disabled=move || busy.get()
                    on:click=move |_| export(false)
                >
                    {move || tr.t(if advanced.get() { "settings-export-button" } else { "simple-save-report" })}
                </button>
                <AdvancedOnly>
                    <button
                        type="button"
                        class="btn btn-outline"
                        disabled=move || busy.get()
                        on:click=move |_| export(true)
                    >
                        {move || tr.t("settings-export-json-button")}
                    </button>
                </AdvancedOnly>
            </div>
            <AdvancedOnly>
                <p class="subtle">{move || tr.t("settings-export-json-note")}</p>
                <p class="subtle small">{move || tr.t("settings-export-schema")}</p>
            </AdvancedOnly>
            {move || {
                saved
                    .get()
                    .map(|path| {
                        view! {
                            <div role="status">
                                <p class="section-label">{tr.t("settings-export-saved")}</p>
                                <code class="profile-url">{path}</code>
                            </div>
                        }
                    })
            }}
            {move || {
                failed
                    .get()
                    .map(|err| view! { <p class="error" role="alert">{tr.t(err.message_id())}</p> })
            }}
        </section>
    }
}

/// "Your data": what Vestige keeps and for how long, and "Delete all my data" behind a
/// confirmation box. After deleting, the app shows the first-run screens again.
#[component]
fn DataCard() -> impl IntoView {
    let tr = use_tr();
    let ThemeCtx(theme) = expect_context::<ThemeCtx>();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let confirmed = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(None::<vestige_ipc::IpcError>);

    let delete = move |_| {
        if busy.get_untracked() || !confirmed.get_untracked() {
            return;
        }
        busy.set(true);
        failed.set(None);
        spawn_local(async move {
            match ipc::delete_all_data(true).await {
                Ok(fresh) => {
                    // Settings went with the data: back to the defaults, then the first-run
                    // screens (the status no longer has an accepted consent).
                    theme.set(fresh.theme);
                    status.set(Some(fresh));
                }
                Err(err) => {
                    failed.set(Some(err));
                    busy.set(false);
                }
            }
        });
    };

    view! {
        <section class="card" aria-labelledby="data-title">
            <h2 id="data-title">{move || tr.t("settings-data")}</h2>
            <ul class="facts">
                <li>{icon(Icon::Profiles)} <span>{move || tr.t("settings-data-profile")}</span></li>
                <li>{icon(Icon::Dashboard)} <span>{move || tr.t("settings-data-latest")}</span></li>
                <li>{icon(Icon::History)} <span>{move || tr.t("settings-data-history")}</span></li>
                <li>{icon(Icon::Globe)} <span>{move || tr.t("settings-data-lookups")}</span></li>
                <li>{icon(Icon::Lock)} <span>{move || tr.t("settings-data-password")}</span></li>
            </ul>
            <h3>{move || tr.t("settings-delete-all")}</h3>
            <p>{move || tr.t(keychain_message(status, "settings-delete-all-body"))}</p>
            <p class="note">{move || tr.t(keychain_message(status, "settings-delete-all-note"))}</p>
            <label class="checkbox">
                <input
                    type="checkbox"
                    prop:checked=move || confirmed.get()
                    on:change=move |ev| confirmed.set(event_target_checked(&ev))
                />
                <span>{move || tr.t("settings-delete-all-confirm")}</span>
            </label>
            <div class="btn-row">
                <button
                    type="button"
                    class="btn btn-danger-outline"
                    disabled=move || !confirmed.get() || busy.get()
                    on:click=delete
                >
                    {move || tr.t("settings-delete-all")}
                </button>
            </div>
            {move || {
                failed
                    .get()
                    .map(|err| view! { <p class="error" role="alert">{tr.t(err.message_id())}</p> })
            }}
        </section>
    }
}

/// The message id for a text that names the keychain (Windows Credential Manager, or the
/// Secret Service on Linux).
fn keychain_message(
    status: RwSignal<Option<vestige_ipc::AppStatus>>,
    id: &'static str,
) -> &'static str {
    status
        .get()
        .map(|s| s.keychain)
        .unwrap_or_default()
        .message_id(id)
}
