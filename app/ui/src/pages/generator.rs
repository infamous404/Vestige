//! Password generator page: random characters, made by the backend with the operating
//! system's secure random generator.
//!
//! The password lives only in this page's state: it is never saved, logged or sent anywhere,
//! and it is cleared when the user leaves the page, makes a new one, or after
//! [`PASSWORD_HIDE_SECS`]. Only the options are remembered (by the backend, in the encrypted
//! database). The strength shown is computed from the real options, never guessed.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::generator::{
    CharClass, GeneratorOptions, MAX_LENGTH, MIN_LENGTH, SHORT_HINT_BELOW, Strength,
};
use vestige_ipc::PASSWORD_HIDE_SECS;
use zeroize::Zeroize as _;

use crate::app::{Errors, StatusCtx};
use crate::components::{PageFrame, SectionTabs};
use crate::display::{AdvancedOnly, SimpleOnly, use_advanced};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;
use crate::pages::shell::{Nav, Page};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CopyState {
    Idle,
    Copied(u32),
    Cleared,
    Failed,
}

fn strength_keys(strength: Strength) -> (&'static str, &'static str, &'static str) {
    match strength {
        Strength::Basic => (
            "generator-strength-basic",
            "generator-strength-basic-help",
            "strength-basic",
        ),
        Strength::Good => (
            "generator-strength-good",
            "generator-strength-good-help",
            "strength-good",
        ),
        Strength::Strong => (
            "generator-strength-strong",
            "generator-strength-strong-help",
            "strength-strong",
        ),
        Strength::VeryStrong => (
            "generator-strength-very-strong",
            "generator-strength-very-strong-help",
            "strength-very-strong",
        ),
    }
}

/// Simple: three lengths instead of the slider (any length 8 to 128 stays in Advanced).
const SIMPLE_LENGTHS: [(u8, &str); 3] = [
    (12, "simple-length-short"),
    (20, "simple-length-normal"),
    (32, "simple-length-long"),
];

fn char_class(c: char) -> &'static str {
    match CharClass::of(c) {
        CharClass::Lower | CharClass::Upper => "pw-letter",
        CharClass::Digit => "pw-digit",
        CharClass::Symbol => "pw-symbol",
    }
}

/// The page's sections: make a password, or check one you use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Make,
    Check,
}

#[component]
pub(crate) fn GeneratorPage() -> impl IntoView {
    let tr = use_tr();
    let tab = RwSignal::new(Tab::Make);
    let errors = Errors::get();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let options = RwSignal::new(
        status
            .get_untracked()
            .map(|s| s.generator.normalized())
            .unwrap_or_default(),
    );
    // The only copy of the password in the page (besides what the browser engine renders).
    let password = RwSignal::new(String::new());
    let timed_out = RwSignal::new(false);
    let copy_state = RwSignal::new(CopyState::Idle);
    // Screen-reader announcements; never the password itself.
    let announce = RwSignal::new(String::new());
    let hide_timer = StoredValue::new_local(None::<TimeoutHandle>);
    let copy_timer = StoredValue::new_local(None::<TimeoutHandle>);
    // Answers to older requests are dropped (the slider can send many).
    let request = StoredValue::new(0_u64);

    let wipe = move || {
        password.try_update(|p| p.zeroize());
    };
    let restart_hide_timer = move || {
        if let Some(handle) = hide_timer.try_get_value().flatten() {
            handle.clear();
        }
        let handle = set_timeout_with_handle(
            move || {
                wipe();
                timed_out.try_set(true);
                copy_state.try_set(CopyState::Idle);
            },
            Duration::from_secs(u64::from(PASSWORD_HIDE_SECS)),
        )
        .ok();
        hide_timer.try_set_value(handle);
    };

    let generate = move || {
        let chosen = options.get_untracked().normalized();
        let number = request.get_value() + 1;
        request.set_value(number);
        spawn_local(async move {
            match ipc::generate_password(chosen).await {
                Ok(generated) => {
                    if request.try_get_value() != Some(number) {
                        return;
                    }
                    password.try_update(|p| {
                        p.zeroize();
                        p.push_str(&generated.password);
                    });
                    // `generated` wipes its own copy when dropped here.
                    drop(generated);
                    timed_out.set(false);
                    copy_state.set(CopyState::Idle);
                    announce.set(tr.t("generator-announce-new"));
                    restart_hide_timer();
                    status.update(|s| {
                        if let Some(s) = s {
                            s.generator = chosen;
                        }
                    });
                }
                Err(_) => errors.0.set(Some("generator-error")),
            }
        });
    };
    generate();

    on_cleanup(move || {
        wipe();
        if let Some(handle) = hide_timer.try_get_value().flatten() {
            handle.clear();
        }
        if let Some(handle) = copy_timer.try_get_value().flatten() {
            handle.clear();
        }
    });

    let copy = move |_| {
        let text = password.get_untracked();
        if text.is_empty() {
            return;
        }
        spawn_local(async move {
            match ipc::copy_password(text).await {
                Ok(result) => {
                    let secs = result.clear_after_secs;
                    copy_state.set(CopyState::Copied(secs));
                    announce.set(tr.t_counts("generator-copied", &[("secs", u64::from(secs))]));
                    if let Some(handle) = copy_timer.try_get_value().flatten() {
                        handle.clear();
                    }
                    let handle = set_timeout_with_handle(
                        move || {
                            if matches!(copy_state.try_get_untracked(), Some(CopyState::Copied(_)))
                            {
                                copy_state.try_set(CopyState::Cleared);
                            }
                        },
                        Duration::from_secs(u64::from(secs)),
                    )
                    .ok();
                    copy_timer.try_set_value(handle);
                }
                Err(_) => {
                    copy_state.set(CopyState::Failed);
                    announce.set(tr.t("generator-copy-failed"));
                }
            }
        });
    };

    let set_option = move |change: &dyn Fn(&mut GeneratorOptions)| {
        options.update(|o| {
            change(o);
            *o = o.normalized();
        });
        generate();
    };

    let bits = move || options.with(GeneratorOptions::whole_bits);
    let length = move || options.with(|o| o.length);
    let advanced = use_advanced();

    let switch = move |id: &'static str,
                       title_key: &'static str,
                       help_key: &'static str,
                       get: fn(&GeneratorOptions) -> bool,
                       set: fn(&mut GeneratorOptions, bool)| {
        let help_id = format!("{id}-help");
        view! {
            <div class="settings-row">
                <div class="label">
                    <strong id=id>{move || tr.t(title_key)}</strong>
                    <span id=help_id.clone()>{move || tr.t(help_key)}</span>
                </div>
                <label class="switch">
                    <input
                        type="checkbox"
                        role="switch"
                        aria-labelledby=id
                        aria-describedby=help_id
                        prop:checked=move || options.with(get)
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            set_option(&|o| set(o, on));
                        }
                    />
                    <span class="switch-track" aria-hidden="true"></span>
                </label>
            </div>
        }
    };

    view! {
        <PageFrame title="simple-nav-generator" purpose="page-purpose-generator">
            <SectionTabs
                current=tab
                tabs=vec![(Tab::Make, "generator-tab-make"), (Tab::Check, "generator-check-title")]
                label="page-sections"
            />
            <Show when=move || tab.get() == Tab::Make>
            <section class="card generator-card" aria-labelledby="generator-output-title">
                <h2 id="generator-output-title" class="visually-hidden">
                    {move || tr.t("generator-output-title")}
                </h2>
                <p class="visually-hidden" role="status" aria-live="polite">
                    {move || announce.get()}
                </p>
                {move || {
                    if timed_out.get() {
                        view! {
                            <p class="pw-output pw-empty">
                                {tr.t_counts(
                                    "generator-timed-out",
                                    &[("minutes", u64::from(PASSWORD_HIDE_SECS / 60))],
                                )}
                            </p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <div class="pw-output" aria-hidden="true">
                                {move || {
                                    password
                                        .with(|p| {
                                            p.chars()
                                                .map(|c| {
                                                    view! {
                                                        <span class=char_class(c)>{c.to_string()}</span>
                                                    }
                                                })
                                                .collect_view()
                                        })
                                }}
                            </div>
                            <p class="visually-hidden">
                                {move || tr.t("generator-output-title")} ": "
                                {move || password.get()}
                            </p>
                        }
                            .into_any()
                    }
                }}
                <AdvancedOnly>
                    <p class="pw-legend" aria-hidden="true">
                        <span class="pw-letter">{move || tr.t("generator-legend-letters")}</span>
                        <span class="pw-digit">{move || tr.t("generator-legend-digits")}</span>
                        <span class="pw-symbol">{move || tr.t("generator-legend-symbols")}</span>
                    </p>
                </AdvancedOnly>
                <div class="generator-bar">
                    {move || {
                        let (label, help, class) = strength_keys(Strength::from_bits(bits()));
                        view! {
                            <div class="strength">
                                <p class=format!("strength-label {class}")>
                                    {icon(Icon::Shield)}
                                    <span>{tr.t(label)}</span>
                                    <AdvancedOnly>
                                        <span class="strength-bits">
                                            {tr.t_counts("generator-bits-short", &[("bits", u64::from(bits()))])}
                                        </span>
                                    </AdvancedOnly>
                                </p>
                                <p class="subtle">{tr.t(help)}</p>
                            </div>
                        }
                    }}
                    <div class="btn-row">
                        <button
                            type="button"
                            class="btn btn-outline"
                            on:click=move |_| generate()
                        >
                            {icon(Icon::Refresh)}
                            <span>{move || tr.t(if advanced.get() { "generator-new" } else { "simple-another" })}</span>
                        </button>
                        <button
                            type="button"
                            class=move || if advanced.get() { "btn btn-primary" } else { "btn btn-primary btn-main" }
                            disabled=move || timed_out.get() || password.with(String::is_empty)
                            on:click=copy
                        >
                            {icon(Icon::Copy)}
                            <span>{move || tr.t("generator-copy")}</span>
                        </button>
                    </div>
                </div>
                {move || match copy_state.get() {
                    CopyState::Idle => None,
                    CopyState::Copied(secs) => Some(
                        view! {
                            <p class="banner banner-info">
                                {icon(Icon::Info)}
                                <span>{tr.t_counts("generator-copied", &[("secs", u64::from(secs))])}</span>
                            </p>
                        }
                            .into_any(),
                    ),
                    CopyState::Cleared => Some(
                        view! { <p class="subtle">{tr.t("generator-clipboard-cleared")}</p> }
                            .into_any(),
                    ),
                    CopyState::Failed => Some(
                        view! {
                            <p class="banner banner-danger">
                                {icon(Icon::Warning)} <span>{tr.t("generator-copy-failed")}</span>
                            </p>
                        }
                            .into_any(),
                    ),
                }}
                <AdvancedOnly>
                    <p class="subtle">
                        {move || {
                            options
                                .with(|o| {
                                    tr.t_counts(
                                        "generator-bits-explained",
                                        &[
                                            ("bits", u64::from(o.whole_bits())),
                                            ("length", u64::from(o.length)),
                                            ("chars", o.alphabet().len() as u64),
                                        ],
                                    )
                                })
                        }}
                    </p>
                </AdvancedOnly>
            </section>

            <SimpleOnly>
                <section class="card" aria-labelledby="simple-length-title">
                    <div class="settings-row">
                        <div class="label">
                            <strong id="simple-length-title">{move || tr.t("generator-length")}</strong>
                        </div>
                        <div class="segmented" role="group" aria-labelledby="simple-length-title">
                            {SIMPLE_LENGTHS
                                .into_iter()
                                .map(|(n, key)| {
                                    view! {
                                        <button
                                            type="button"
                                            class="seg-btn"
                                            class:active=move || length() == n
                                            aria-pressed=move || (length() == n).to_string()
                                            on:click=move |_| set_option(&|o| o.length = n)
                                        >
                                            {move || tr.t(key)}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </section>
            </SimpleOnly>
            <AdvancedOnly>
            <section class="card" aria-labelledby="generator-options-title">
                <h2 id="generator-options-title">{move || tr.t("generator-options-title")}</h2>
                <div class="settings-row">
                    <div class="label">
                        <label for="generator-length">
                            <strong>{move || tr.t("generator-length")}</strong>
                        </label>
                        <span id="generator-length-help">
                            {move || {
                                tr.t_counts(
                                    "generator-length-help",
                                    &[("min", u64::from(MIN_LENGTH)), ("max", u64::from(MAX_LENGTH))],
                                )
                            }}
                        </span>
                    </div>
                    <div class="length-control">
                        <input
                            type="range"
                            id="generator-length"
                            min=MIN_LENGTH
                            max=MAX_LENGTH
                            step="1"
                            aria-describedby="generator-length-help"
                            prop:value=move || length().to_string()
                            on:input=move |ev| {
                                if let Ok(n) = event_target_value(&ev).parse::<u8>() {
                                    set_option(&|o| o.length = n);
                                }
                            }
                        />
                        <input
                            type="number"
                            class="length-number"
                            min=MIN_LENGTH
                            max=MAX_LENGTH
                            aria-label=move || tr.t("generator-length-number")
                            prop:value=move || length().to_string()
                            on:change=move |ev| {
                                let n = event_target_value(&ev)
                                    .parse::<u16>()
                                    .map_or(MIN_LENGTH, |n| n.min(u16::from(MAX_LENGTH)) as u8);
                                set_option(&|o| o.length = n);
                            }
                        />
                    </div>
                </div>
                <Show when=move || { length() < SHORT_HINT_BELOW }>
                    <p class="hint">
                        {move || {
                            tr.t_counts("generator-short-hint", &[("n", u64::from(SHORT_HINT_BELOW))])
                        }}
                    </p>
                </Show>
                <p class="subtle">{move || tr.t("generator-lower-always")}</p>
                {switch(
                    "generator-upper",
                    "generator-upper",
                    "generator-upper-help",
                    |o| o.upper,
                    |o, v| o.upper = v,
                )}
                {switch(
                    "generator-digits",
                    "generator-digits",
                    "generator-digits-help",
                    |o| o.digits,
                    |o, v| o.digits = v,
                )}
                {switch(
                    "generator-symbols",
                    "generator-symbols",
                    "generator-symbols-help",
                    |o| o.symbols,
                    |o, v| o.symbols = v,
                )}
                // Options: Advanced only (their saved values still apply in Simple).
                    {switch(
                        "generator-look-alikes",
                        "generator-look-alikes",
                        "generator-look-alikes-help",
                        |o| o.avoid_look_alikes,
                        |o, v| o.avoid_look_alikes = v,
                    )}
                    {switch(
                        "generator-one-of-each",
                        "generator-one-of-each",
                        "generator-one-of-each-help",
                        |o| o.one_of_each,
                        |o, v| o.one_of_each = v,
                    )}
            </section>
            </AdvancedOnly>
            </Show>

            <Show when=move || tab.get() == Tab::Check>
                <PasswordCheck />
            </Show>

            <Show when=move || tab.get() == Tab::Make>
            <section class="card" aria-labelledby="generator-privacy-title">
                <h2 id="generator-privacy-title">{move || tr.t("generator-privacy-title")}</h2>
                <ul class="plain-list">
                    <li>{move || tr.t("generator-privacy-random")}</li>
                    <li>
                        {move || {
                            tr.t_counts(
                                "generator-privacy-nothing-saved",
                                &[("minutes", u64::from(PASSWORD_HIDE_SECS / 60))],
                            )
                        }}
                    </li>
                    <li>
                        {move || {
                            tr.t_counts(
                                platform_message("generator-privacy-clipboard"),
                                &[("secs", u64::from(vestige_ipc::CLIPBOARD_CLEAR_SECS))],
                            )
                        }}
                    </li>
                    <li>{move || tr.t("generator-privacy-manager")}</li>
                </ul>
            </section>
            </Show>
        </PageFrame>
    }
}

/// "Is my password safe?" (moved from Home, `docs/design/ui-v3.md` section 12). The password lives
/// in its field only: read once when the check starts and the field emptied at once; only the
/// first 5 characters of its SHA-1 leave the computer. The answer shows here only: never saved,
/// never in the history, never scored, gone when the page is left.
#[component]
fn PasswordCheck() -> impl IntoView {
    let tr = use_tr();
    let field = NodeRef::<leptos::html::Input>::new();
    let outcome = RwSignal::new(None::<(vestige_core::scan::PasswordOutcome, u64)>);
    let checking = RwSignal::new(false);
    let error = RwSignal::new(None::<vestige_ipc::IpcError>);
    let added = RwSignal::new(false);
    let StatusCtx(status) = expect_context::<StatusCtx>();
    // A note instead of an answer: the field was empty, or demo mode (nothing is looked up, so
    // "not found" would be a false reassurance).
    let note = RwSignal::new(None::<&'static str>);
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let typed = field
            .get_untracked()
            .map(|input| {
                let value = input.value();
                input.set_value("");
                value
            })
            .unwrap_or_default();
        if checking.get_untracked() {
            return;
        }
        outcome.set(None);
        let demo = status.with_untracked(|s| s.as_ref().is_some_and(|s| s.demo));
        if typed.is_empty() || demo {
            note.set(Some(if demo {
                "generator-check-demo"
            } else {
                "generator-check-empty"
            }));
            return;
        }
        note.set(None);
        checking.set(true);
        error.set(None);
        spawn_local(async move {
            let asked_at = (js_sys::Date::now() / 1000.0) as u64;
            added.try_set(false);
            match ipc::check_password(typed).await {
                Ok(result) => {
                    outcome.try_set(Some((result, asked_at)));
                }
                Err(err) => {
                    error.try_set(Some(err));
                }
            }
            checking.try_set(false);
        });
    };
    let Nav(page) = expect_context::<Nav>();
    let leaked = move || {
        matches!(
            outcome.get(),
            Some((vestige_core::scan::PasswordOutcome::Checked { times_seen }, _)) if times_seen > 0
        )
    };
    let add_to_plan = move |_| {
        spawn_local(async move {
            match ipc::add_password_step().await {
                Ok(()) => {
                    added.try_set(true);
                }
                Err(err) => {
                    error.try_set(Some(err));
                }
            }
        });
    };
    let answer = move || {
        let (result, asked_at) = outcome.get()?;
        crate::pages::dashboard::password_key(Some(result))
            .map(|key| tr.t(key))
            .or_else(|| crate::pages::dashboard::password_message(tr, Some(result), asked_at))
    };
    view! {
        <section class="card" aria-labelledby="password-check-title">
            // The tab above already names it; the heading stays for screen readers.
            <h2 id="password-check-title" class="visually-hidden">{move || tr.t("generator-check-title")}</h2>
            <form class="field" on:submit=on_submit>
                <label class="field-label" for="check-password">
                    {move || tr.t("firstrun-password-label")}
                </label>
                <div class="add-row">
                    <input
                        id="check-password"
                        class="input"
                        type="password"
                        // "new-password": browsers neither fill it in nor offer to save it.
                        autocomplete="new-password"
                        autocapitalize="off"
                        spellcheck="false"
                        aria-describedby="password-help"
                        node_ref=field
                    />
                    <button type="submit" class="btn btn-outline btn-sm">
                        {move || tr.t("generator-check-button")}
                    </button>
                </div>
                <p id="password-help" class="note small">
                    {icon(Icon::Lock)}
                    <span>{move || tr.t("profile-password-help")}</span>
                </p>
            </form>
            <p class="simple-line" role="status" aria-live="polite">
                {move || {
                    if checking.get() {
                        Some(tr.t("scan-running"))
                    } else {
                        note.get().map(|key| tr.t(key)).or_else(answer)
                    }
                }}
            </p>
            // Found in a leak: offer the plan step (only a count is saved, never the password).
            <Show when=move || leaked() && !added.get()>
                <div class="btn-row">
                    <button type="button" class="btn btn-primary" on:click=add_to_plan>
                        {move || tr.t("generator-check-add-plan")}
                    </button>
                </div>
            </Show>
            <Show when=move || added.get()>
                <p class="note">
                    {icon(Icon::Check)}
                    <span>{move || tr.t("generator-check-added")}</span>
                    " "
                    <button type="button" class="link-button" on:click=move |_| page.set(Page::ActionPlan)>
                        {move || tr.t("simple-nav-plan")}
                    </button>
                </p>
            </Show>
            {move || {
                error.get().map(|err| view! { <p class="banner banner-danger" role="alert">{tr.t(err.message_id())}</p> })
            }}
        </section>
    }
}

/// The Windows or Linux wording of a text that names a system service (see
/// `vestige_ipc::Keychain::message_id`).
fn platform_message(id: &'static str) -> &'static str {
    use_context::<StatusCtx>()
        .and_then(|StatusCtx(status)| status.get_untracked())
        .map(|s| s.keychain)
        .unwrap_or_default()
        .message_id(id)
}
