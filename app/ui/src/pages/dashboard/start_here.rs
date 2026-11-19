//! "Start here": a short checklist for new users on the Dashboard. Each step ticks itself from
//! what is already saved (profile, latest result, resolved marks); nothing new is stored except
//! the "dismissed" choice. Hidden in demo mode, once every step is done, or when dismissed.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::scan::ScanResult;
use vestige_ipc::Profile;

use crate::app::{Errors, StatusCtx};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;

#[component]
pub(crate) fn StartHere(
    profile: RwSignal<Profile>,
    scan: RwSignal<Option<ScanResult>>,
) -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let errors = Errors::get();
    let resolved_any = RwSignal::new(false);
    // Reload the resolved marks whenever the result changes (a new check, a new plan).
    Effect::new(move |_| {
        scan.track();
        spawn_local(async move {
            if let Ok(plan) = ipc::get_action_plan().await {
                resolved_any.try_set(!plan.resolved.is_empty());
            }
        });
    });
    let steps = move || {
        let p = profile.get();
        let result = scan.get();
        [
            (
                "start-step-profile",
                !p.emails.is_empty() || !p.usernames.is_empty(),
            ),
            (
                "start-step-exposure",
                result
                    .as_ref()
                    .is_some_and(|r| r.breach_checked_at().is_some()),
            ),
            (
                "start-step-username",
                result.as_ref().is_some_and(|r| r.profiles.is_some()),
            ),
            ("start-step-action", resolved_any.get()),
        ]
    };
    let hidden = move || {
        status
            .get()
            .is_none_or(|s| s.demo || s.start_here_dismissed)
            || steps().iter().all(|(_, done)| *done)
    };
    let dismiss = move |_| {
        spawn_local(async move {
            match ipc::dismiss_start_here().await {
                Ok(updated) => status.set(Some(updated)),
                Err(_) => errors.save_failed(),
            }
        });
    };
    view! {
        <Show when=move || !hidden()>
            <section class="card start-here" aria-labelledby="start-here-title">
                <div class="card-top">
                    <h2 id="start-here-title">{move || tr.t("start-title")}</h2>
                    <button type="button" class="btn btn-ghost btn-sm" on:click=dismiss>
                        {move || tr.t("start-dismiss")}
                    </button>
                </div>
                <ol class="start-steps">
                    {move || {
                        steps()
                            .into_iter()
                            .map(|(key, done)| {
                                view! {
                                    <li class:done=done>
                                        <span class="start-mark" aria-hidden="true">
                                            {done.then(|| icon(Icon::Check))}
                                        </span>
                                        <span>{tr.t(key)}</span>
                                        <span class="sr-done">
                                            {done.then(|| tr.t("start-done"))}
                                        </span>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>
            </section>
        </Show>
    }
}
