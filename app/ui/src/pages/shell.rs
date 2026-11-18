//! Main layout: top bar, sidebar navigation, page content.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::connections::ConnectionsPage;
use super::dashboard::Dashboard;
use super::generator::GeneratorPage;
use super::history::HistoryPage;
use super::ledger::LedgerPage;
use super::plan::ActionPlanPage;
use super::practices::PracticesPage;
use super::profiles::ProfilesPage;
use super::settings::Settings;
use crate::app::{Errors, LanguageSwitch, StatusCtx, ThemeToggle, Wordmark};
use crate::display::DisplaySwitch;
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Dashboard,
    Profiles,
    ActionPlan,
    History,
    /// Live snapshot of this computer's connections (nothing saved).
    Connections,
    /// Random password generator (nothing saved).
    Generator,
    /// Trusted tools, habits and official sources (text only).
    Practices,
    /// What Vestige sent over the network this session.
    Ledger,
    Settings,
    /// Component gallery with fake data. Development builds only.
    DesignPreview,
}

/// Current page, provided as context so pages can navigate (e.g. "View action plan").
#[derive(Clone, Copy)]
pub(crate) struct Nav(pub(crate) RwSignal<Page>);

const NAV: [(Page, &str, Icon); 9] = [
    (Page::Dashboard, "nav-dashboard", Icon::Dashboard),
    (Page::Profiles, "nav-profiles", Icon::Profiles),
    (Page::ActionPlan, "nav-action-plan", Icon::ActionPlan),
    (Page::History, "nav-history", Icon::History),
    (Page::Connections, "nav-connections", Icon::Link),
    (Page::Generator, "nav-generator", Icon::Key),
    (Page::Practices, "nav-practices", Icon::Shield),
    (Page::Ledger, "nav-ledger", Icon::Globe),
    (Page::Settings, "nav-settings", Icon::Settings),
];

fn nav_button(page: RwSignal<Page>, target: Page, key: &'static str, glyph: Icon) -> impl IntoView {
    let tr = use_tr();
    view! {
        <li>
            <button
                type="button"
                class="nav-item"
                class:active=move || page.get() == target
                aria-current=move || (page.get() == target).then_some("page")
                on:click=move |_| page.set(target)
            >
                {icon(glyph)}
                <span>{move || tr.t(key)}</span>
            </button>
        </li>
    }
}

#[component]
pub(crate) fn MainShell() -> impl IntoView {
    let tr = use_tr();
    // Browser preview only: `#page=settings` etc. opens a page directly.
    let start = match crate::ipc::preview_value("page").as_deref() {
        Some("profiles") => Page::Profiles,
        Some("plan") => Page::ActionPlan,
        Some("history") => Page::History,
        Some("generator") => Page::Generator,
        Some("connections") => Page::Connections,
        Some("practices") => Page::Practices,
        Some("ledger") => Page::Ledger,
        Some("settings") => Page::Settings,
        Some("design") if cfg!(debug_assertions) => Page::DesignPreview,
        _ => Page::Dashboard,
    };
    let page = RwSignal::new(start);
    provide_context(Nav(page));
    let errors = Errors(RwSignal::new(None));
    provide_context(errors);
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let dismiss_webview_notice = move |_| {
        spawn_local(async move {
            match ipc::dismiss_webview_notice().await {
                Ok(updated) => status.set(Some(updated)),
                Err(_) => errors.save_failed(),
            }
        });
    };

    view! {
        <a class="skip-link" href="#main">{move || tr.t("skip-link")}</a>
        <div class="shell">
            <header class="topbar">
                <Wordmark />
                <div class="topbar-actions">
                    <DisplaySwitch />
                    <LanguageSwitch />
                    <ThemeToggle />
                </div>
            </header>
            <nav class="sidebar" aria-label=move || tr.t("nav-label")>
                <ul>
                    {NAV
                        .into_iter()
                        .map(|(target, key, glyph)| nav_button(page, target, key, glyph))
                        .collect_view()}
                    {cfg!(debug_assertions)
                        .then(|| {
                            view! {
                                <li class="nav-sep" aria-hidden="true"></li>
                                {nav_button(
                                    page,
                                    Page::DesignPreview,
                                    "nav-design-preview",
                                    Icon::Sparkles,
                                )}
                            }
                        })}
                </ul>
            </nav>
            <main id="main" class="content" tabindex="-1">
                // One-time notice (Windows): the web engine is Microsoft's and has its own
                // diagnostic data, which Vestige does not control.
                <Show when=move || status.get().is_some_and(|s| s.webview_notice_due)>
                    <section
                        class="banner banner-info shell-notice"
                        role="note"
                        aria-labelledby="webview-notice-title"
                    >
                        <p class="banner-title" id="webview-notice-title">
                            {icon(Icon::Info)} {move || tr.t("webview-notice-title")}
                        </p>
                        <p>{move || tr.t("webview-notice-body")}</p>
                        <p class="subtle">{move || tr.t("webview-notice-tip")}</p>
                        <div class="btn-row">
                            <button
                                type="button"
                                class="btn btn-outline btn-sm"
                                on:click=dismiss_webview_notice
                            >
                                {move || tr.t("webview-notice-dismiss")}
                            </button>
                        </div>
                    </section>
                </Show>
                {move || {
                    errors
                        .0
                        .get()
                        .map(|key| {
                            view! {
                                <p class="banner banner-danger shell-error" role="alert">
                                    {icon(Icon::Warning)} <span>{tr.t(key)}</span>
                                    <button
                                        type="button"
                                        class="btn btn-outline btn-sm"
                                        on:click=move |_| errors.0.set(None)
                                    >
                                        {tr.t("error-dismiss")}
                                    </button>
                                </p>
                            }
                        })
                }}
                {move || match page.get() {
                    Page::Dashboard => view! { <Dashboard /> }.into_any(),
                    Page::Profiles => view! { <ProfilesPage /> }.into_any(),
                    Page::ActionPlan => view! { <ActionPlanPage /> }.into_any(),
                    Page::History => view! { <HistoryPage /> }.into_any(),
                    Page::Generator => view! { <GeneratorPage /> }.into_any(),
                    Page::Connections => view! { <ConnectionsPage /> }.into_any(),
                    Page::Practices => view! { <PracticesPage /> }.into_any(),
                    Page::Ledger => view! { <LedgerPage /> }.into_any(),
                    Page::Settings => view! { <Settings /> }.into_any(),
                    Page::DesignPreview => design_preview().into_any(),
                }}
            </main>
        </div>
    }
}

#[cfg(debug_assertions)]
fn design_preview() -> impl IntoView {
    view! { <super::design_preview::DesignPreview /> }
}

#[cfg(not(debug_assertions))]
fn design_preview() -> impl IntoView {
    view! { <Dashboard /> }
}
