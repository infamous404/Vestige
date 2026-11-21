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
use super::settings::Settings;
use crate::app::{Errors, LanguageSwitch, StatusCtx, ThemeToggle, Wordmark};
use crate::display::{AdvancedOnly, DisplaySwitch, SimpleOnly};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Dashboard,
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

/// The sidebar in groups: what each part of Vestige is for. Settings sits apart at the end.
/// One sidebar entry: page, message id, icon.
type NavItem = (Page, &'static str, Icon);

const NAV_GROUPS: [(&str, &[NavItem]); 5] = [
    (
        "nav-group-check",
        &[
            (Page::Dashboard, "nav-dashboard", Icon::Dashboard),
            (Page::ActionPlan, "nav-action-plan", Icon::ActionPlan),
            (Page::History, "nav-history", Icon::History),
        ],
    ),
    (
        "nav-group-computer",
        &[(Page::Connections, "nav-connections", Icon::Link)],
    ),
    (
        "nav-group-tools",
        &[(Page::Generator, "nav-generator", Icon::Key)],
    ),
    (
        "nav-group-learn",
        &[(Page::Practices, "nav-practices", Icon::Shield)],
    ),
    (
        "nav-group-transparency",
        &[(Page::Ledger, "nav-ledger", Icon::Globe)],
    ),
];

/// The Simple sidebar: six entries, no groups (`docs/design/simple-mode-v2.md`, section 2).
/// History is reached from Home ("See past checks") and the Network ledger from the top-bar
/// request line; both stay in the Advanced sidebar.
const SIMPLE_NAV: [NavItem; 5] = [
    (Page::Dashboard, "nav-dashboard", Icon::Dashboard),
    (Page::ActionPlan, "nav-action-plan", Icon::ActionPlan),
    (Page::Connections, "nav-connections", Icon::Link),
    (Page::Generator, "nav-generator", Icon::Key),
    (Page::Practices, "nav-practices", Icon::Shield),
];

fn nav_button(page: RwSignal<Page>, target: Page, key: &'static str, glyph: Icon) -> impl IntoView {
    let tr = use_tr();
    // Simple uses everyday page names (docs/design/simple-mode-v2.md, section 5).
    let advanced = crate::display::use_advanced();
    let key = move || match (advanced.get(), target) {
        (false, Page::Dashboard) => "simple-nav-home",
        (false, Page::ActionPlan) => "simple-nav-plan",
        (false, Page::History) => "simple-nav-history",
        (false, Page::Connections) => "simple-nav-computer",
        (false, Page::Generator) => "simple-nav-generator",
        (false, Page::Practices) => "simple-nav-learn",
        (false, Page::Ledger) => "simple-nav-ledger",
        _ => key,
    };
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
                <span>{move || tr.t(key())}</span>
            </button>
        </li>
    }
}

/// The next step from an empty page: a button to the Dashboard, where checks start.
pub(crate) fn go_to_dashboard() -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    // Simple calls the Dashboard "Home".
    let advanced = crate::display::use_advanced();
    view! {
        <div class="btn-row">
            <button type="button" class="btn btn-primary" on:click=move |_| page.set(Page::Dashboard)>
                {move || tr.t(if advanced.get() { "empty-go-dashboard" } else { "simple-go-home" })}
            </button>
        </div>
    }
}

/// How often the top-bar indicator asks the backend for the count (local IPC only).
const TRUST_REFRESH: std::time::Duration = std::time::Duration::from_secs(4);

/// Top-bar trust indicator: "N requests sent this session", from the Network ledger (a number
/// only). It refreshes on its own and opens the ledger when clicked. Simple says it as a
/// sentence ("Vestige has sent 2 requests since you opened it").
#[component]
fn TrustIndicator(page: RwSignal<Page>) -> impl IntoView {
    let tr = use_tr();
    let advanced = crate::display::use_advanced();
    let count = RwSignal::new(0_u64);
    let refresh = move || {
        spawn_local(async move {
            if let Ok(n) = ipc::ledger_count().await {
                count.try_set(n);
            }
        });
    };
    refresh();
    // Also right after a page change (a check may just have ended).
    Effect::new(move |_| {
        page.track();
        refresh();
    });
    if let Ok(handle) = set_interval_with_handle(refresh, TRUST_REFRESH) {
        on_cleanup(move || handle.clear());
    }
    view! {
        <button
            type="button"
            class="trust-chip"
            title=move || tr.t("trust-help")
            on:click=move |_| page.set(Page::Ledger)
        >
            {icon(Icon::Globe)}
            <span>
                {move || {
                    let key = if advanced.get() { "trust-requests" } else { "simple-trust-requests" };
                    tr.t_counts(key, &[("count", count.get())])
                }}
            </span>
        </button>
    }
}

#[component]
pub(crate) fn MainShell() -> impl IntoView {
    let tr = use_tr();
    // Browser preview only: `#page=settings` etc. opens a page directly.
    let start = match crate::ipc::preview_value("page").as_deref() {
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
    // A new page starts at its top (the window keeps the old scroll position otherwise).
    Effect::new(move |previous: Option<Page>| {
        let now = page.get();
        if previous.is_some_and(|p| p != now)
            && let Some(window) = web_sys::window()
        {
            window.scroll_to_with_x_and_y(0.0, 0.0);
        }
        now
    });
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
                    <TrustIndicator page=page />
                    <DisplaySwitch />
                    <LanguageSwitch />
                    // Simple: light or dark is in Settings (fewer buttons up here).
                    <AdvancedOnly>
                        <ThemeToggle />
                    </AdvancedOnly>
                </div>
            </header>
            <nav class="sidebar" aria-label=move || tr.t("nav-label")>
                <ul>
                    <AdvancedOnly>
                        {NAV_GROUPS
                            .into_iter()
                            .map(|(group, items)| {
                                view! {
                                    <li class="nav-group">{move || tr.t(group)}</li>
                                    {items
                                        .iter()
                                        .map(|&(target, key, glyph)| nav_button(page, target, key, glyph))
                                        .collect_view()}
                                }
                            })
                            .collect_view()}
                        <li class="nav-sep" aria-hidden="true"></li>
                    </AdvancedOnly>
                    <SimpleOnly>
                        {SIMPLE_NAV
                            .into_iter()
                            .map(|(target, key, glyph)| nav_button(page, target, key, glyph))
                            .collect_view()}
                    </SimpleOnly>
                    {nav_button(page, Page::Settings, "nav-settings", Icon::Settings)}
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
