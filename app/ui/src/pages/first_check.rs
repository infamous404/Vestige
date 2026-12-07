//! First run, step 2 of 3: the email address and the first check. One field, one sentence saying
//! what is sent and to whom, **Check**. A password check is offered behind a link. Step 3 is the
//! result, on Home. "Skip" goes straight to Home (for example to check only a username).
//!
//! The email address goes to the backend once (as from the profile card); the window keeps only
//! the masked address it gets back. The password is read once from its field when the check
//! starts, and the field is emptied at once.

use leptos::ev::SubmitEvent;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_ipc::IpcError;

use crate::app::{LanguageSwitch, Wordmark};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon_with_class};
use crate::ipc;

#[component]
pub(crate) fn FirstCheck(on_done: Callback<()>) -> impl IntoView {
    let tr = use_tr();
    let email = RwSignal::new(String::new());
    let show_password = RwSignal::new(false);
    let password = NodeRef::<html::Input>::new();
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<IpcError>);

    let finish = move || {
        spawn_local(async move {
            // Not fatal if it cannot be saved: the first-run screens simply show again next time.
            let _ = ipc::finish_walkthrough().await;
            on_done.run(());
        });
    };

    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let typed = email.get_untracked().trim().to_owned();
        if typed.is_empty() {
            error.set(Some(IpcError::InvalidEmail));
            return;
        }
        busy.set(true);
        error.set(None);
        // The password leaves its field once, now; the field is emptied at once.
        let secret = password
            .get_untracked()
            .map(|input| {
                let value = input.value();
                input.set_value("");
                value
            })
            .filter(|value| !value.is_empty());
        spawn_local(async move {
            match ipc::add_email(typed).await {
                Ok(_) | Err(IpcError::AlreadyAdded) => {}
                Err(err) => {
                    // Nothing was checked: the password goes back into its field, so the
                    // next try still checks it.
                    if let (Some(input), Some(value)) = (password.get_untracked(), &secret) {
                        input.set_value(value);
                    }
                    error.set(Some(err));
                    busy.set(false);
                    return;
                }
            }
            email.set(String::new());
            match ipc::run_scan(secret).await {
                Ok(_) => finish(),
                Err(err) => {
                    error.set(Some(err));
                    busy.set(false);
                }
            }
        });
    };

    view! {
        <main id="main" class="center-screen">
            // `novalidate`: Vestige's own error, in the app's language, for every invalid address.
            <form
                class="card consent first-run"
                novalidate
                on:submit=submit
                aria-labelledby="first-check-title"
                aria-label=move || tr.t("walkthrough-label")
            >
                <div class="card-top">
                    <Wordmark />
                    <LanguageSwitch />
                </div>
                <p class="first-run-step">
                    {move || tr.t_counts("walkthrough-step", &[("current", 2), ("total", 3)])}
                </p>
                <h1 id="first-check-title">{move || tr.t("firstrun-email-title")}</h1>
                <label class="field-label" for="first-email">
                    {move || tr.t("firstrun-email-label")}
                </label>
                <input
                    id="first-email"
                    class="input input-large"
                    type="email"
                    autocomplete="off"
                    spellcheck="false"
                    placeholder=move || tr.t("profile-email-placeholder")
                    aria-describedby="first-email-help"
                    aria-invalid=move || error.get().is_some().to_string()
                    prop:value=move || email.get()
                    on:input=move |ev| {
                        email.set(event_target_value(&ev));
                        error.set(None);
                    }
                />
                <p id="first-email-help" class="note">
                    {icon_with_class(Icon::Lock, "icon icon-sm")}
                    <span>{move || tr.t("firstrun-what-sent")}</span>
                </p>
                <Show
                    when=move || show_password.get()
                    fallback=move || {
                        view! {
                            <button
                                type="button"
                                class="link-button"
                                on:click=move |_| show_password.set(true)
                            >
                                {move || tr.t("firstrun-password-link")}
                            </button>
                        }
                    }
                >
                    <label class="field-label" for="first-password">
                        {move || tr.t("firstrun-password-label")}
                    </label>
                    <input
                        id="first-password"
                        class="input input-large"
                        type="password"
                        // "new-password": browsers neither fill it in nor offer to save it.
                        autocomplete="new-password"
                        autocapitalize="off"
                        spellcheck="false"
                        aria-describedby="first-password-help"
                        node_ref=password
                    />
                    <p id="first-password-help" class="note">
                        {icon_with_class(Icon::Lock, "icon icon-sm")}
                        <span>{move || tr.t("firstrun-password-note")}</span>
                    </p>
                </Show>
                <Show when=move || error.get().is_some()>
                    <p class="error" role="alert">
                        {move || error.get().map(|e| tr.t(e.message_id())).unwrap_or_default()}
                    </p>
                </Show>
                <Show when=move || busy.get()>
                    <p class="first-run-busy" role="status" aria-live="polite">
                        <span class="spinner" aria-hidden="true"></span>
                        <span>{move || tr.t("simple-checking")}</span>
                    </p>
                </Show>
                <div class="actions">
                    <button
                        type="button"
                        class="link-button"
                        disabled=move || busy.get()
                        on:click=move |_| finish()
                    >
                        {move || tr.t("walkthrough-skip")}
                    </button>
                    <button type="submit" class="btn btn-primary btn-main" disabled=move || busy.get()>
                        {move || tr.t("simple-check")}
                    </button>
                </div>
            </form>
        </main>
    }
}
