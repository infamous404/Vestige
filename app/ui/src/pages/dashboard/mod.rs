//! Dashboard: profile, "New scan", and the results of the latest scan (or the fake example in
//! demo mode).

pub(crate) mod format;
mod profile;
mod results;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::ProfileHit;
use vestige_core::scan::ScanResult;
use vestige_ipc::{IpcError, Profile};

use super::shell::{Nav, Page};
use crate::app::{Errors, StatusCtx};
use crate::components::ScoreGauge;
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;
use profile::ProfileCard;
use results::Results;

#[component]
pub(crate) fn Dashboard() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let Nav(page) = expect_context::<Nav>();
    let profile = RwSignal::new(Profile::default());
    let scan = RwSignal::new(None::<ScanResult>);
    let scanning = RwSignal::new(false);
    let error = RwSignal::new(None::<IpcError>);
    // The password field. Its value is read once, when a scan starts, and never kept.
    let password = NodeRef::<leptos::html::Input>::new();
    // Browser preview: `#why` opens the panel (for screenshots).
    let show_why = RwSignal::new(ipc::preview_flag("why"));
    let errors = Errors::get();

    spawn_local(async move {
        if let Some(p) = errors.loaded(ipc::get_profile().await) {
            profile.set(p);
        }
        if let Some(latest) = errors.loaded(ipc::latest_scan().await) {
            scan.set(latest);
        }
    });

    // Demo mode, or a demo result on screen (the real app only returns one in demo mode).
    let demo = move || {
        status.get().is_some_and(|s| s.demo) || scan.with(|s| s.as_ref().is_some_and(|s| s.demo))
    };
    let offline = move || status.get().is_some_and(|s| s.offline);
    let can_scan = move || !scanning.get() && (demo() || !profile.get().emails.is_empty());

    let start_scan = move |_| {
        if scanning.get_untracked() {
            return;
        }
        scanning.set(true);
        error.set(None);
        // Take the password out of the field and empty the field at once: it is never kept in
        // the UI's state.
        let typed = password
            .get_untracked()
            .map(|input| {
                let value = input.value();
                input.set_value("");
                value
            })
            .unwrap_or_default();
        spawn_local(async move {
            let secret = (!typed.is_empty()).then_some(typed);
            match ipc::run_scan(secret).await {
                Ok(result) => {
                    scan.set(Some(result));
                    show_why.set(false);
                }
                Err(err) => error.set(Some(err)),
            }
            scanning.set(false);
        });
    };

    view! {
        <div class="page-head">
            <h1>{move || tr.t("dashboard-title")}</h1>
            <button
                type="button"
                class="btn btn-primary"
                disabled=move || !can_scan()
                on:click=start_scan
            >
                {move || tr.t("dashboard-new-scan")}
            </button>
        </div>

        <div class="stack">
            <Show when=demo>
                <p class="banner banner-warning" role="note">
                    {icon(Icon::Sparkles)} <span>{move || tr.t("demo-banner")}</span>
                </p>
            </Show>
            <Show when=move || offline() && !demo()>
                <p class="banner banner-info" role="note">
                    {icon(Icon::Info)} <span>{move || tr.t("offline-banner")}</span>
                </p>
            </Show>

            <Show when=move || !demo()>
                <ProfileCard profile=profile password=password scan=scan />
            </Show>

            <Show when=move || scanning.get()>
                <section class="card scanning" role="status" aria-live="polite">
                    <span class="spinner" aria-hidden="true"></span>
                    <div>
                        <h2>{move || tr.t("scan-running")}</h2>
                        <p>
                            {move || {
                                tr.t_counts(
                                    "scan-running-body",
                                    &[("count", profile.get().emails.len() as u64)],
                                )
                            }}
                        </p>
                    </div>
                </section>
            </Show>

            <Show when=move || error.get().is_some()>
                <p class="banner banner-danger" role="alert">
                    {move || error.get().map(|e| tr.t(e.message_id())).unwrap_or_default()}
                </p>
            </Show>

            {move || match scan.get() {
                Some(result) => view! { <Results scan=result show_why=show_why /> }.into_any(),
                None => {
                    view! {
                        <div class="dash-top">
                            <section class="card score-card" aria-labelledby="score-title">
                                <h2 id="score-title">{move || tr.t("card-score-title")}</h2>
                                <ScoreGauge score=None level=None />
                            </section>
                            <section class="card card-glow summary-card" aria-labelledby="summary-title">
                                <h2 id="summary-title">{move || tr.t("card-summary-title")}</h2>
                                <p>{move || tr.t("summary-empty")}</p>
                                <p class="callout-title">
                                    {icon(Icon::Warning)} {move || tr.t("card-key-exposures")}
                                </p>
                                <div class="callout callout-warning">
                                    <p class="subtle">{move || tr.t("exposures-empty")}</p>
                                </div>
                            </section>
                        </div>
                    }
                        .into_any()
                }
            }}

            <section class="card profiles-card" aria-labelledby="profiles-title">
                <h2 id="profiles-title">{move || tr.t("card-profiles-title")}</h2>
                {move || {
                    let Some(p) = scan.with(|s| s.as_ref().and_then(|s| s.profiles.clone()))
                    else {
                        return view! { <p class="empty-note">{tr.t("profiles-dashboard-none")}</p> }
                            .into_any();
                    };
                    let found: Vec<ProfileHit> = p.found().cloned().collect();
                    let counts = tr.t_counts(
                        "profiles-dashboard-counts",
                        &[
                            ("found", found.len() as u64),
                            ("uncertain", p.uncertain().count() as u64),
                        ],
                    );
                    view! {
                        <p class="subtle">{counts}</p>
                        <div class="profile-list">
                            {found
                                .into_iter()
                                .take(DASHBOARD_PROFILES)
                                .map(|h| {
                                    view! {
                                        <div class="profile-row">
                                            <span class="site-icon">{icon(Icon::Globe)}</span>
                                            <span class="who">
                                                <strong>{h.site.clone()}</strong>
                                                <span>
                                                    {(!h.sensitive).then(|| tr.t(h.group().message_id()))}
                                                </span>
                                            </span>
                                            {h
                                                .sensitive
                                                .then(|| {
                                                    view! {
                                                        <span class="tag tag-danger">
                                                            {tr.t("profiles-sensitive-tag")}
                                                        </span>
                                                    }
                                                })}
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }}
                <div class="btn-row">
                    <button
                        type="button"
                        class="btn btn-outline"
                        on:click=move |_| page.set(Page::Profiles)
                    >
                        {move || tr.t("profiles-view-all")}
                    </button>
                </div>
            </section>
        </div>
    }
}

/// Profiles listed on the dashboard; the Profiles page shows them all.
const DASHBOARD_PROFILES: usize = 4;
