//! "Your profile": email addresses and usernames (saved, encrypted), and the optional password
//! to check (never saved).
//!
//! The window is treated as untrusted. Once added, an email address is only shown masked (the
//! full address stays in the backend). The password never enters the UI's state: it lives in
//! the input field only, and the dashboard takes it out and empties the field when a scan
//! starts.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::scan::ScanResult;
use vestige_ipc::{IpcError, Profile};

use crate::app::Errors;
use crate::i18n::use_tr;
use crate::icons::{Icon, icon, icon_with_class};
use crate::ipc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Email,
    Username,
}

/// One chip: what to show, and how the backend knows the entry.
#[derive(Clone, PartialEq, Eq)]
enum Entry {
    /// `label` is "Email 1 (j•••@e•••.com)".
    Email {
        id: i64,
        label: String,
    },
    Username(String),
}

impl Entry {
    fn label(&self) -> String {
        match self {
            Self::Email { label, .. } => label.clone(),
            Self::Username(name) => name.clone(),
        }
    }

    fn key(&self) -> String {
        match self {
            // The label is part of the key: numbers shift when an earlier address is removed.
            Self::Email { id, label } => format!("e{id}:{label}"),
            Self::Username(name) => format!("u{name}"),
        }
    }
}

/// A chip list with an "Add" form for one kind of entry.
fn entries(
    kind: Kind,
    profile: RwSignal<Profile>,
    scan: RwSignal<Option<ScanResult>>,
) -> impl IntoView {
    let tr = use_tr();
    let draft = RwSignal::new(String::new());
    let errors = Errors::get();
    let error = RwSignal::new(None::<IpcError>);
    let (label_key, placeholder_key, input_type, field_id) = match kind {
        Kind::Email => (
            "profile-emails",
            "profile-email-placeholder",
            "email",
            "new-email",
        ),
        Kind::Username => (
            "profile-usernames",
            "profile-username-placeholder",
            "text",
            "new-username",
        ),
    };

    let add = move |ev: SubmitEvent| {
        ev.prevent_default();
        let value = draft.get_untracked();
        if value.trim().is_empty() {
            return;
        }
        spawn_local(async move {
            let result = match kind {
                Kind::Email => ipc::add_email(value).await,
                Kind::Username => ipc::add_username(value).await,
            };
            match result {
                Ok(updated) => {
                    profile.set(updated);
                    draft.set(String::new());
                    error.set(None);
                }
                Err(err) => error.set(Some(err)),
            }
        });
    };
    let remove = move |entry: Entry| {
        spawn_local(async move {
            let result = match entry {
                Entry::Email { id, .. } => ipc::remove_email(id).await,
                Entry::Username(name) => ipc::remove_username(name).await,
            };
            match result {
                Ok(updated) => {
                    profile.set(updated);
                    // What was known about the removed entry is gone: show the result without it.
                    if let Some(latest) = errors.loaded(ipc::latest_scan().await) {
                        scan.set(latest);
                    }
                }
                Err(_) => errors.save_failed(),
            }
        });
    };
    let items = move || -> Vec<Entry> {
        let p = profile.get();
        match kind {
            Kind::Email => p
                .emails
                .into_iter()
                .enumerate()
                .map(|(index, e)| Entry::Email {
                    id: e.id,
                    label: super::results::email_label(tr, index, &e.masked),
                })
                .collect(),
            Kind::Username => p.usernames.into_iter().map(Entry::Username).collect(),
        }
    };

    view! {
        <div class="field">
            <label class="field-label" for=field_id>
                {move || tr.t(label_key)}
            </label>
            <ul class="chips">
                <For
                    each=items
                    key=Entry::key
                    children=move |value| {
                        let shown = value.label();
                        let aria = value.label();
                        view! {
                            <li class="chip">
                                <span>{shown}</span>
                                <button
                                    type="button"
                                    class="chip-remove"
                                    aria-label=move || {
                                        tr.t_strings("profile-remove", &[("item", aria.clone())])
                                    }
                                    on:click=move |_| remove(value.clone())
                                >
                                    "×"
                                </button>
                            </li>
                        }
                    }
                />
            </ul>
            <form class="add-row" on:submit=add>
                <input
                    id=field_id
                    class="input"
                    type=input_type
                    autocomplete="off"
                    spellcheck="false"
                    placeholder=move || tr.t(placeholder_key)
                    aria-invalid=move || error.get().is_some().to_string()
                    prop:value=move || draft.get()
                    on:input=move |ev| draft.set(event_target_value(&ev))
                />
                <button type="submit" class="btn btn-outline btn-sm">
                    {move || tr.t("profile-add")}
                </button>
            </form>
            <Show when=move || error.get().is_some()>
                <p class="error small" role="alert">
                    {move || error.get().map(|e| tr.t(e.message_id())).unwrap_or_default()}
                </p>
            </Show>
        </div>
    }
}

#[component]
pub(crate) fn ProfileCard(
    profile: RwSignal<Profile>,
    /// The password field itself. Its value is never copied into a signal.
    password: NodeRef<leptos::html::Input>,
    /// Reloaded after a removal: the removed entry's results leave the page (and the score) at once.
    scan: RwSignal<Option<ScanResult>>,
) -> impl IntoView {
    let tr = use_tr();
    // After setup (something in the profile and a first result), the card folds to one line;
    // "Edit" opens it again. Display only.
    let editing = RwSignal::new(false);
    let set_up = move || {
        let p = profile.get();
        (!p.emails.is_empty() || !p.usernames.is_empty()) && scan.with(Option::is_some)
    };
    let folded = move || set_up() && !editing.get();
    view! {
        <section class="card profile-card" aria-labelledby="profile-title">
            <div class="card-top">
                <h2 id="profile-title">{move || tr.t("profile-title")}</h2>
                <Show when=set_up>
                    <button
                        type="button"
                        class="btn btn-outline btn-sm"
                        aria-expanded=move || (!folded()).to_string()
                        on:click=move |_| editing.update(|e| *e = !*e)
                    >
                        {move || tr.t(if folded() { "profile-edit" } else { "profile-done" })}
                    </button>
                </Show>
            </div>
            <Show when=folded>
                <p class="subtle">
                    {move || {
                        let p = profile.get();
                        tr.t_counts(
                            "profile-folded",
                            &[
                                ("emails", p.emails.len() as u64),
                                ("usernames", p.usernames.len() as u64),
                            ],
                        )
                    }}
                </p>
            </Show>
            <Show when=move || !folded()>
            <div class="profile-grid">
                {entries(Kind::Email, profile, scan)}
                <div>
                    {entries(Kind::Username, profile, scan)}
                    <p class="subtle small">{move || tr.t("profile-usernames-help")}</p>
                </div>
                <div class="field">
                    <label class="field-label" for="check-password">
                        {move || tr.t("profile-password")}
                    </label>
                    <input
                        id="check-password"
                        class="input"
                        type="password"
                        // "new-password": browsers neither fill it in nor offer to save it.
                        autocomplete="new-password"
                        autocapitalize="off"
                        spellcheck="false"
                        aria-describedby="password-help"
                        node_ref=password
                    />
                    <p id="password-help" class="note small">
                        {icon_with_class(Icon::Lock, "icon icon-sm")}
                        <span>{move || tr.t("profile-password-help")}</span>
                    </p>
                </div>
            </div>
            <Show when=move || profile.get().emails.is_empty()>
                <p class="note small">
                    {icon(Icon::Info)}
                    <span>{move || tr.t("profile-no-emails")}</span>
                </p>
            </Show>
            </Show>
        </section>
    }
}
