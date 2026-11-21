//! Shown when the encrypted database cannot be opened. Explains why. When the data cannot be
//! decrypted, offers "Start fresh" behind an explicit confirmation; nothing is ever deleted
//! without it.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_ipc::StorageProblem;

use crate::app::{LanguageSwitch, StatusCtx, Wordmark};
use crate::i18n::use_tr;
use crate::ipc;

#[component]
pub(crate) fn StorageErrorScreen(problem: StorageProblem) -> impl IntoView {
    let tr = use_tr();
    let message_key = match problem {
        StorageProblem::KeyMissing => "storage-error-key-missing",
        StorageProblem::WrongKey => "storage-error-wrong-key",
        StorageProblem::Keychain => "storage-error-keychain",
        StorageProblem::TooNew => "storage-error-too-new",
        StorageProblem::InUse => "storage-error-in-use",
        StorageProblem::Other => "storage-error-other",
    };
    // Windows Credential Manager or the Secret Service on Linux: the wording names the right one.
    let keychain = use_context::<StatusCtx>()
        .and_then(|StatusCtx(status)| status.get_untracked())
        .map(|s| s.keychain)
        .unwrap_or_default();
    let message_key = keychain.message_id(message_key);
    let can_reset = matches!(
        problem,
        StorageProblem::KeyMissing | StorageProblem::WrongKey
    );

    view! {
        <main id="main" class="center-screen">
            <section class="card storage-error" aria-labelledby="storage-title">
                <div class="card-top">
                    <Wordmark />
                    <LanguageSwitch />
                </div>
                <h1 id="storage-title">{move || tr.t("storage-error-title")}</h1>
                <p role="alert">{move || tr.t(message_key)}</p>
                <p class="muted">{move || tr.t("storage-error-help")}</p>
                {can_reset.then(|| view! { <StartFresh /> })}
            </section>
        </main>
    }
}

/// Confirmation + "Start fresh" button.
#[component]
fn StartFresh() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let confirmed = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let failed = RwSignal::new(false);

    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if !confirmed.get() || busy.get() {
            return;
        }
        busy.set(true);
        failed.set(false);
        spawn_local(async move {
            match ipc::reset_storage(true).await {
                // The new status has no storage problem, so the app moves on to the consent
                // screen of a fresh install.
                Ok(new_status) => status.set(Some(new_status)),
                Err(_) => {
                    failed.set(true);
                    busy.set(false);
                }
            }
        });
    };

    view! {
        <form class="reset-box" on:submit=submit aria-labelledby="reset-title">
            <h2 id="reset-title">{move || tr.t("storage-reset-title")}</h2>
            <p>{move || tr.t("storage-reset-body")}</p>
            <label class="checkbox">
                <input
                    type="checkbox"
                    required=true
                    prop:checked=move || confirmed.get()
                    on:change=move |ev| confirmed.set(event_target_checked(&ev))
                />
                <span>{move || tr.t("storage-reset-confirm")}</span>
            </label>
            <Show when=move || failed.get()>
                <p class="error" role="alert">{move || tr.t("storage-reset-failed")}</p>
            </Show>
            <div class="actions">
                <button
                    type="submit"
                    class="btn btn-danger-outline"
                    disabled=move || !confirmed.get() || busy.get()
                >
                    {move || tr.t("storage-reset-button")}
                </button>
            </div>
        </form>
    }
}
