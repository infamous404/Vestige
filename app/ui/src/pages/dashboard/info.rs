//! "Your information" (`docs/design/ui-v3.md`, section 12): the one place for what Vestige
//! checks for you. One list (each item masked where it is private, with a remove button), one
//! add field with a type choice, and Home's one **Check** with the reason next to it when it
//! cannot run.
//!
//! The window is treated as untrusted: once added, an email address or a phone number is only
//! shown masked (the full value stays in the backend). Usernames stay in full (public, and you
//! must recognise them; decided 2026-11-16).

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::scan::ScanResult;
use vestige_ipc::{IpcError, Profile};

use super::phones::PhoneOnceCheck;
use super::usernames::{OnceCheck, UsernameCtl, UsernameListFacts};
use crate::app::{Errors, StatusCtx};
use crate::display::AdvancedOnly;
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;

/// What an item of Your information is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InfoKind {
    Email,
    Username,
    /// The user's own phone number, read offline (`docs/design/phone-lookup.md`).
    Phone,
}

impl InfoKind {
    /// The kinds the type choice offers today.
    const OFFERED: [Self; 3] = [Self::Email, Self::Username, Self::Phone];

    fn name_key(self) -> &'static str {
        match self {
            Self::Email => "home-type-email",
            Self::Username => "home-type-username",
            Self::Phone => "home-type-phone",
        }
    }

    /// (label of the add field, placeholder, input type)
    fn field(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Email => ("home-add-email", "profile-email-placeholder", "email"),
            Self::Username => ("home-add-username", "profile-username-placeholder", "text"),
            Self::Phone => ("home-add-phone", "home-phone-placeholder", "tel"),
        }
    }
}

/// One item: its kind, how the backend knows it, and what the window shows.
#[derive(Clone, PartialEq, Eq)]
struct Item {
    kind: InfoKind,
    /// The email's or phone's row id, or the username itself.
    id: String,
    /// "Email 1" / "Username" / "Phone 1".
    tag: String,
    /// The masked address or number, or the username.
    shown: String,
}

impl Item {
    fn key(&self) -> String {
        // The tag is part of the key: numbers shift when an earlier address is removed.
        format!("{:?}:{}:{}", self.kind, self.id, self.tag)
    }
}

/// Why Home's Check cannot run now, or `None` when it can.
pub(crate) fn check_blocker(
    profile: &Profile,
    running: bool,
    demo: bool,
    offline: bool,
) -> Option<&'static str> {
    if running {
        Some("home-why-running")
    } else if demo || !profile.emails.is_empty() || !profile.phones.is_empty() {
        // Phone numbers are read on this computer: they can be checked offline too.
        None
    } else if profile.usernames.is_empty() {
        Some("home-why-empty")
    } else if offline {
        Some("home-why-offline")
    } else {
        None
    }
}

#[component]
pub(crate) fn YourInformation(
    profile: RwSignal<Profile>,
    /// Reloaded after a removal: the removed item's results leave the page (and the score).
    scan: RwSignal<Option<ScanResult>>,
    users: UsernameCtl,
    /// Home's one Check.
    check: Callback<()>,
    /// Why Check cannot run now (a message id), shown next to it.
    blocker: Signal<Option<&'static str>>,
    /// Check is the page's main action until there is a result (then "Show me how" is).
    main: Signal<bool>,
    /// Phone results on the page (a removed number's result leaves with it).
    phones: RwSignal<Vec<vestige_ipc::PhoneResult>>,
) -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let errors = Errors::get();
    let kind = RwSignal::new(InfoKind::Email);
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<IpcError>);

    let add = move |ev: SubmitEvent| {
        ev.prevent_default();
        let value = draft.get_untracked();
        if value.trim().is_empty() {
            return;
        }
        let what = kind.get_untracked();
        spawn_local(async move {
            let result = match what {
                InfoKind::Email => ipc::add_email(value).await,
                InfoKind::Username => ipc::add_username(value).await,
                InfoKind::Phone => ipc::add_phone(value).await,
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
    let remove = move |item: Item| {
        spawn_local(async move {
            let result = match item.kind {
                InfoKind::Email => match item.id.parse() {
                    Ok(id) => ipc::remove_email(id).await,
                    Err(_) => return,
                },
                InfoKind::Username => ipc::remove_username(item.id).await,
                InfoKind::Phone => match item.id.parse() {
                    Ok(id) => {
                        let removed = ipc::remove_phone(id).await;
                        if removed.is_ok() {
                            phones.update(|list| list.retain(|r| r.id != id));
                        }
                        removed
                    }
                    Err(_) => return,
                },
            };
            match result {
                Ok(updated) => {
                    profile.set(updated);
                    // What was known about the removed item is gone: show the result without it.
                    if let Some(latest) = errors.loaded(ipc::latest_scan().await) {
                        scan.set(latest);
                    }
                }
                Err(_) => errors.save_failed(),
            }
        });
    };
    let items = move || -> Vec<Item> {
        let p = profile.get();
        let emails = p.emails.into_iter().enumerate().map(|(i, e)| Item {
            kind: InfoKind::Email,
            id: e.id.to_string(),
            tag: tr.t_strings("home-item-email", &[("n", (i + 1).to_string())]),
            shown: e.masked,
        });
        let usernames = p.usernames.into_iter().map(|name| Item {
            kind: InfoKind::Username,
            id: name.clone(),
            tag: tr.t("home-type-username"),
            shown: name,
        });
        let numbers = p.phones.into_iter().enumerate().map(|(i, ph)| Item {
            kind: InfoKind::Phone,
            id: ph.id.to_string(),
            tag: tr.t_strings("home-item-phone", &[("n", (i + 1).to_string())]),
            shown: ph.masked,
        });
        emails.chain(usernames).chain(numbers).collect()
    };
    let field = move || kind.get().field();

    view! {
        <section class="card info-card" aria-labelledby="info-title">
            <h2 id="info-title">{move || tr.t("home-info-title")}</h2>
            <p class="subtle">{move || tr.t("home-info-intro")}</p>

            <Show
                when=move || {
                    profile.with(|p| !p.emails.is_empty() || !p.usernames.is_empty() || !p.phones.is_empty())
                }
                fallback=move || view! { <p class="info-empty">{move || tr.t("home-info-empty")}</p> }
            >
                <ul class="info-list">
                    <For
                        each=items
                        key=Item::key
                        children=move |item| {
                            let label = format!("{} ({})", item.tag, item.shown);
                            let (tag, shown) = (item.tag.clone(), item.shown.clone());
                            view! {
                                <li class="info-item">
                                    <span class="info-text">
                                        <span class="info-tag">{tag}</span>
                                        <span class="info-value">{shown}</span>
                                    </span>
                                    <button
                                        type="button"
                                        class="info-remove"
                                        aria-label=move || {
                                            tr.t_strings("profile-remove", &[("item", label.clone())])
                                        }
                                        on:click=move |_| remove(item.clone())
                                    >
                                        "×"
                                    </button>
                                </li>
                            }
                        }
                    />
                </ul>
            </Show>

            // The main action right after the list, so it stays in the first screen.
            <div class="check-row">
                <button
                    type="button"
                    class="btn btn-main"
                    class:btn-primary=move || main.get()
                    class:btn-outline=move || !main.get()
                    disabled=move || blocker.get().is_some()
                    aria-describedby="check-why"
                    on:click=move |_| check.run(())
                >
                    {move || tr.t("simple-check")}
                </button>
                <p id="check-why" class="reason" aria-live="polite">
                    {move || blocker.get().map(|key| tr.t(key))}
                </p>
            </div>
            <p class="note small">{move || tr.t("home-what-sent")}</p>
            <Show when=move || kind.get() == InfoKind::Phone || profile.with(|p| !p.phones.is_empty())>
                <p class="note small">{move || tr.t("home-phone-sent")}</p>
            </Show>

            <form class="info-add" on:submit=add>
                <div class="segmented" role="group" aria-label=move || tr.t("home-type")>
                    {InfoKind::OFFERED
                        .into_iter()
                        .map(|k| {
                            view! {
                                <button
                                    type="button"
                                    class="seg-btn"
                                    class:active=move || kind.get() == k
                                    aria-pressed=move || (kind.get() == k).to_string()
                                    on:click=move |_| {
                                        kind.set(k);
                                        error.set(None);
                                    }
                                >
                                    {move || tr.t(k.name_key())}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <label class="field-label" for="info-new">{move || tr.t(field().0)}</label>
                <div class="add-row">
                    <input
                        id="info-new"
                        class="input"
                        type=move || field().2
                        autocomplete="off"
                        spellcheck="false"
                        placeholder=move || tr.t(field().1)
                        aria-invalid=move || error.get().is_some().to_string()
                        aria-describedby="info-hint"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                    <button type="submit" class="btn btn-outline btn-sm">
                        {move || tr.t("profile-add")}
                    </button>
                </div>
                <p id="info-hint" class="subtle small">
                    {move || (kind.get() == InfoKind::Phone).then(|| tr.t("home-phone-hint"))}
                </p>
                <Show when=move || error.get().is_some()>
                    <p class="error small" role="alert">
                        {move || error.get().map(|e| tr.t(e.message_id())).unwrap_or_default()}
                    </p>
                </Show>
            </form>

            // A setting that changes what leaves the computer is visible in both views.
            <Show when=move || status.get().is_some_and(|s| s.username_host_sites)>
                <p class="banner banner-warning" role="note">
                    {icon(Icon::Warning)}
                    <span>{move || tr.t("profiles-host-sites-on")}</span>
                </p>
            </Show>


            <AdvancedOnly>
                <div class="info-advanced">
                    <OnceCheck ctl=users />
                    <PhoneOnceCheck />
                    <UsernameListFacts ctl=users />
                </div>
            </AdvancedOnly>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vestige_ipc::ProfileEmail;

    fn with(emails: usize, usernames: usize) -> Profile {
        Profile {
            emails: (0..emails)
                .map(|i| ProfileEmail {
                    id: i as i64,
                    masked: "n•••@e•••.com".into(),
                })
                .collect(),
            usernames: (0..usernames).map(|i| format!("sample_{i}")).collect(),
            phones: Vec::new(),
        }
    }

    #[test]
    fn check_says_why_it_cannot_run() {
        assert_eq!(
            check_blocker(&with(0, 0), false, false, false),
            Some("home-why-empty")
        );
        assert_eq!(
            check_blocker(&with(1, 0), true, false, false),
            Some("home-why-running")
        );
        assert_eq!(
            check_blocker(&with(0, 1), false, false, true),
            Some("home-why-offline")
        );
        // Emails still run offline (saved results); demo runs with an empty list.
        assert_eq!(check_blocker(&with(1, 1), false, false, true), None);
        assert_eq!(check_blocker(&with(0, 0), false, true, false), None);
        assert_eq!(check_blocker(&with(0, 1), false, false, false), None);
        // A phone number alone can be checked, offline too (nothing is sent).
        let mut phone_only = with(0, 0);
        phone_only.phones.push(vestige_ipc::ProfilePhone {
            id: 1,
            masked: "+1 ••• ••• ••23".into(),
        });
        assert_eq!(check_blocker(&phone_only, false, false, true), None);
    }

    #[test]
    fn phone_is_offered_with_a_phone_field() {
        assert!(InfoKind::OFFERED.contains(&InfoKind::Phone));
        assert_eq!(InfoKind::Phone.field().2, "tel");
    }
}
