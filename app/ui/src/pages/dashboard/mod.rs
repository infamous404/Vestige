//! Dashboard, the home page: the inputs (emails, usernames, optional password) and "Check my exposure",
//! "Check a username" and the username-check results in place, the score and summary of the
//! latest result, and Your top 3 actions (or the fake example in demo mode).

pub(crate) mod format;
mod profile;
mod results;
mod simple;
mod usernames;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::scan::ScanResult;
use vestige_ipc::{IpcError, Profile};

use crate::app::{Errors, StatusCtx};
use crate::components::{PageFrame, ScoreGauge};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;
use profile::ProfileCard;
use results::Results;
use simple::SimpleHome;
use usernames::UsernameChecks;

#[component]
pub(crate) fn Dashboard() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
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
    let advanced = crate::display::use_advanced();

    let start_scan = Callback::new(move |()| {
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
    });

    // Simple: Home (`simple.rs`). Advanced: the full dashboard below. Both show the banners,
    // the running check and errors above.
    let banners = move || {
        view! {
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
        }
    };

    move || {
        if !advanced.get() {
            return view! {
                <PageFrame title="simple-nav-home" purpose="page-purpose-home">
                    <div class="stack simple-home">
                        {banners()}
                        <SimpleHome
                            profile=profile
                            scan=scan
                            scanning=scanning
                            password=password
                            start_scan=start_scan
                            can_scan=Signal::derive(can_scan)
                            demo=Signal::derive(demo)
                        />
                    </div>
                </PageFrame>
            }
            .into_any();
        }
        view! {
        <PageFrame title="simple-nav-home" purpose="page-purpose-home">
            {banners()}
            <div class="page-action">
                <button
                    type="button"
                    class="btn btn-primary btn-main"
                    disabled=move || !can_scan()
                    on:click=move |_| start_scan.run(())
                >
                    {move || tr.t("dashboard-new-scan")}
                </button>
            </div>


            <Show when=move || !demo()>
                <ProfileCard profile=profile password=password scan=scan />
            </Show>

            // Check a username (no email needed) and the username-check results, in place.
            <UsernameChecks profile=profile scan=scan />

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
        </PageFrame>
        }
        .into_any()
    }
}
