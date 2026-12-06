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
use crate::app::{Errors, LanguageSwitch, StatusCtx, Wordmark};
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
    /// Clean a file: what a photo or document reveals, and a clean copy (nothing saved).
    Clean,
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

/// One sidebar entry: page, message id (the page's one name, the same in both views), icon.
type NavItem = (Page, &'static str, Icon);

/// The sidebar (`docs/design/ui-v3.md`, section 3): the same entries, names and order in both
/// views. Groups have headings in Advanced only. Records (Past checks, Requests sent) are in
/// Advanced's sidebar only; Simple reaches them from Home ("See past checks") and the top-bar
/// request line. Planned modules get their row here when they are built, never a placeholder:
/// "Check me" (Check), "Check something I received" (Check).
const NAV_TOP: [NavItem; 2] = [
    (Page::Dashboard, "simple-nav-home", Icon::Dashboard),
    (Page::ActionPlan, "simple-nav-plan", Icon::ActionPlan),
];

/// (heading, entries, Advanced only)
const NAV_GROUPS: [(&str, &[NavItem], bool); 3] = [
    (
        "nav-group-check",
        &[(Page::Connections, "simple-nav-computer", Icon::Link)],
        false,
    ),
    (
        "nav-group-tools",
        &[
            (Page::Generator, "simple-nav-generator", Icon::Key),
            (Page::Clean, "simple-nav-clean", Icon::Sparkles),
            (Page::Practices, "simple-nav-learn", Icon::Shield),
        ],
        false,
    ),
    (
        "nav-group-records",
        &[
            (Page::History, "simple-nav-history", Icon::History),
            (Page::Ledger, "simple-nav-ledger", Icon::Globe),
        ],
        true,
    ),
];

fn nav_button(page: RwSignal<Page>, (target, key, glyph): NavItem) -> impl IntoView {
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

/// The next step from an empty page: a button to Home, where checks start.
pub(crate) fn go_to_dashboard() -> impl IntoView {
    let tr = use_tr();
    let Nav(page) = expect_context::<Nav>();
    view! {
        <div class="btn-row">
            <button type="button" class="btn btn-primary" on:click=move |_| page.set(Page::Dashboard)>
                {move || tr.t("simple-go-home")}
            </button>
        </div>
    }
}

/// How often the top-bar indicator asks the backend for the count (local IPC only).
const TRUST_REFRESH: std::time::Duration = std::time::Duration::from_secs(4);

/// Top-bar request line: "Vestige has sent 2 requests since you opened it", from the Network
/// ledger (a number only), the same in both views. It refreshes on its own and opens Requests
/// sent when clicked (a link, not a badge).
#[component]
fn TrustIndicator(page: RwSignal<Page>) -> impl IntoView {
    let tr = use_tr();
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
            <span>{move || tr.t_counts("simple-trust-requests", &[("count", count.get())])}</span>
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
        Some("clean") => Page::Clean,
        Some("connections") => Page::Connections,
        Some("practices") => Page::Practices,
        Some("ledger") => Page::Ledger,
        Some("settings") => Page::Settings,
        Some("design") if cfg!(debug_assertions) => Page::DesignPreview,
        _ => Page::Dashboard,
    };
    let page = RwSignal::new(start);
    provide_context(Nav(page));
    // "Watching traffic" in the top bar while the Traffic tab watches (My computer only).
    let watching = RwSignal::new(false);
    provide_context(super::traffic::TrafficWatching(watching));
    // Narrow windows (under 720 px, CSS) fold the sidebar behind a "Menu" button.
    let menu_open = RwSignal::new(false);
    let menu_button = NodeRef::<leptos::html::Button>::new();
    Effect::new(move |_| {
        page.track();
        menu_open.set(false);
    });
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
                    // Demo mode, always visible (the screenshot script checks for this id and
                    // refuses to take a picture without it).
                    <Show when=move || status.get().is_some_and(|s| s.demo)>
                        <span class="trust-chip demo-chip" id="demo-mode-chip" role="status">
                            {move || tr.t("topbar-demo")}
                        </span>
                    </Show>
                    <Show when=move || watching.get()>
                        <button
                            type="button"
                            class="trust-chip watching"
                            on:click=move |_| page.set(Page::Connections)
                        >
                            <span class="watching-dot" aria-hidden="true"></span>
                            <span>{move || tr.t("traffic-topbar")}</span>
                        </button>
                    </Show>
                    <TrustIndicator page=page />
                    <DisplaySwitch />
                    <LanguageSwitch />
                </div>
            </header>
            <nav
                class="sidebar"
                aria-label=move || tr.t("nav-label")
                on:keydown=move |ev| {
                    if ev.key() == "Escape" && menu_open.get_untracked() {
                        menu_open.set(false);
                        if let Some(button) = menu_button.get_untracked() {
                            let _ = button.focus();
                        }
                    }
                }
            >
                <button
                    type="button"
                    class="menu-toggle"
                    node_ref=menu_button
                    aria-controls="nav-list"
                    aria-expanded=move || menu_open.get().to_string()
                    on:click=move |_| menu_open.update(|open| *open = !*open)
                >
                    {icon(Icon::Menu)}
                    <span>{move || tr.t("nav-menu")}</span>
                </button>
                <ul id="nav-list" class:open=move || menu_open.get()>
                    {NAV_TOP.into_iter().map(|item| nav_button(page, item)).collect_view()}
                    {NAV_GROUPS
                        .into_iter()
                        .map(|(group, items, advanced_only)| {
                            let entries = move || {
                                view! {
                                    // Group headings: Advanced only (the one visual difference).
                                    <AdvancedOnly>
                                        <li class="nav-group">{move || tr.t(group)}</li>
                                    </AdvancedOnly>
                                    <SimpleOnly>
                                        <li class="nav-sep" aria-hidden="true"></li>
                                    </SimpleOnly>
                                    {items.iter().map(|&item| nav_button(page, item)).collect_view()}
                                }
                            };
                            if advanced_only {
                                view! { <AdvancedOnly>{entries()}</AdvancedOnly> }.into_any()
                            } else {
                                entries().into_any()
                            }
                        })
                        .collect_view()}
                    <li class="nav-sep" aria-hidden="true"></li>
                    {nav_button(page, (Page::Settings, "nav-settings", Icon::Settings))}
                    {cfg!(debug_assertions)
                        .then(|| {
                            view! {
                                <li class="nav-sep" aria-hidden="true"></li>
                                {nav_button(
                                    page,
                                    (Page::DesignPreview, "nav-design-preview", Icon::Sparkles),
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
                    Page::Clean => view! { <super::clean::CleanPage /> }.into_any(),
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
