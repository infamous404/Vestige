//! Root component: loads the app status, then shows the first run (agreement, first check)
//! and the main shell (`docs/design/simple-mode-v2.md`, section 4).

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_i18n::Locale;
use vestige_ipc::{AppStatus, StorageProblem, Theme};

use crate::display::DisplayCtx;
use crate::i18n::{Tr, system_locale, use_tr};
use crate::ipc;
use crate::pages::{ConsentScreen, FirstCheck, MainShell, StorageErrorScreen};

/// The active theme, provided as context.
#[derive(Clone, Copy)]
pub(crate) struct ThemeCtx(pub(crate) RwSignal<Theme>);

/// The app status loaded at start-up (version, storage details), provided as context.
#[derive(Clone, Copy)]
pub(crate) struct StatusCtx(pub(crate) RwSignal<Option<AppStatus>>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Loading,
    LoadFailed,
    Storage(StorageProblem),
    /// First-run step 1: what Vestige does and the "this is my own information" agreement.
    Consent,
    /// First-run step 2: the email address and the first check (step 3 is the result on Home).
    FirstCheck,
    Main,
}

#[component]
pub(crate) fn App() -> impl IntoView {
    let tr = Tr::new(system_locale());
    provide_context(tr);
    let theme = RwSignal::new(Theme::Dark);
    provide_context(ThemeCtx(theme));

    let status = RwSignal::new(None::<AppStatus>);
    provide_context(StatusCtx(status));
    let display = RwSignal::new(vestige_ipc::DisplayMode::default());
    provide_context(DisplayCtx(display));
    let load_failed = RwSignal::new(false);
    lock_browser_shortcuts();
    keep_focus_in_page();

    spawn_local(async move {
        match ipc::app_status().await {
            Ok(s) => {
                if let Some(locale) = s.locale.as_deref().and_then(Locale::from_tag) {
                    tr.locale.set(locale);
                }
                theme.set(s.theme);
                display.set(s.display);
                status.set(Some(s));
            }
            Err(_) => load_failed.set(true),
        }
    });

    // Keep <html data-theme>, <html data-display>, <html data-text> and <html lang> in sync for
    // CSS and screen readers. `data-display="simple"` makes text and buttons larger and
    // `data-text="bigger"` (Settings → Bigger text) larger still (CSS only).
    Effect::new(move |_| {
        let (t, l, d) = (theme.get(), tr.locale.get(), display.get());
        let bigger = status.with(|s| s.as_ref().is_some_and(|s| s.bigger_text));
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", t.as_str());
            let _ = root.set_attribute("lang", l.tag());
            let _ = root.set_attribute("data-display", d.as_str());
            let _ = root.set_attribute("data-text", if bigger { "bigger" } else { "normal" });
        }
    });

    let phase = Memo::new(move |_| {
        if load_failed.get() {
            return Phase::LoadFailed;
        }
        match status.get() {
            None => Phase::Loading,
            Some(s) => match s.storage_problem {
                Some(problem) => Phase::Storage(problem),
                None if !s.consent_accepted => Phase::Consent,
                // `walkthrough_done` now means "the first run is finished" (first check done or
                // skipped). Simple is the default view; there is no first-run question.
                None if !s.walkthrough_done => Phase::FirstCheck,
                None => Phase::Main,
            },
        }
    });

    let on_consent = Callback::new(move |()| {
        status.update(|s| {
            if let Some(s) = s {
                s.consent_accepted = true;
            }
        });
    });
    let on_walkthrough_done = Callback::new(move |()| {
        status.update(|s| {
            if let Some(s) = s {
                s.walkthrough_done = true;
            }
        });
    });

    view! {
        <Show when=move || !ipc::in_tauri()>
            <div class="preview-banner" role="note">{move || tr.t("preview-banner")}</div>
        </Show>
        <Show when=move || status.get().is_some_and(|s| s.test_data)>
            <div class="preview-banner" role="note">{move || tr.t("test-data-banner")}</div>
        </Show>
        {move || match phase.get() {
            Phase::Loading => {
                view! {
                    <div class="center-screen">
                        <p class="muted">{move || tr.t("loading")}</p>
                    </div>
                }
                    .into_any()
            }
            Phase::LoadFailed => view! { <StorageErrorScreen problem=StorageProblem::Other /> }.into_any(),
            Phase::Storage(problem) => view! { <StorageErrorScreen problem=problem /> }.into_any(),
            Phase::Consent => view! { <ConsentScreen on_accepted=on_consent /> }.into_any(),
            Phase::FirstCheck => view! { <FirstCheck on_done=on_walkthrough_done /> }.into_any(),
            Phase::Main => view! { <MainShell /> }.into_any(),
        }}
    }
}

/// Release builds inside the app window: the page ignores the browser's own shortcuts (reload,
/// print, save, view source, downloads, history, developer tools) and its context menu outside
/// text fields. A second lock behind the WebView2 setting that turns these keys off; editing
/// keys (copy, paste, select all, undo) are untouched.
fn lock_browser_shortcuts() {
    use wasm_bindgen::JsCast;

    if cfg!(debug_assertions) || !ipc::in_tauri() {
        return;
    }
    // The listeners live as long as the page: their handles are dropped, not removed.
    drop(window_event_listener(leptos::ev::keydown, |event| {
        let key = event.key().to_lowercase();
        let ctrl = event.ctrl_key() || event.meta_key();
        let blocked = matches!(key.as_str(), "f5" | "f7" | "f12")
            || (ctrl && matches!(key.as_str(), "r" | "p" | "s" | "u" | "o" | "j" | "h"))
            || (ctrl && event.shift_key() && key == "i");
        if blocked {
            event.prevent_default();
        }
    }));
    drop(window_event_listener(leptos::ev::contextmenu, |event| {
        let in_text_field = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|element| matches!(element.tag_name().as_str(), "INPUT" | "TEXTAREA"));
        if !in_text_field {
            event.prevent_default();
        }
    }));
}

/// When the focused control disappears, turns disabled or is hidden (a step ends, a button
/// changes, a page or the Menu closes), the browser drops focus to the whole page and keyboard
/// and screen-reader users lose their place. Focus then goes to the page's heading. A click on
/// empty space is left alone: the control focused before it is still there.
fn keep_focus_in_page() {
    use std::cell::RefCell;
    use wasm_bindgen::JsCast;

    thread_local! {
        static LAST: RefCell<Option<web_sys::HtmlElement>> = const { RefCell::new(None) };
    }
    fn gone(el: &web_sys::HtmlElement) -> bool {
        // Nothing on the page is `position: fixed`, so no offset parent means hidden.
        !el.is_connected()
            || el.matches(":disabled").unwrap_or(false)
            || el.offset_parent().is_none()
    }
    drop(window_event_listener(leptos::ev::focusin, |event| {
        let el = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
        LAST.with(|last| *last.borrow_mut() = el);
    }));
    // Removal and disabling fire no reliable event in every engine: a light check instead.
    drop(set_interval_with_handle(
        || {
            let doc = document();
            let stuck = doc.active_element().is_none_or(|a| {
                a.tag_name() == "BODY" || a.dyn_ref::<web_sys::HtmlElement>().is_some_and(gone)
            });
            let lost = LAST.with(|last| last.borrow().as_ref().is_some_and(gone));
            if stuck
                && lost
                && let Some(heading) = doc.query_selector("main h1, h1, h2").ok().flatten()
            {
                let _ = heading.set_attribute("tabindex", "-1");
                let _ = heading.unchecked_into::<web_sys::HtmlElement>().focus();
            }
        },
        std::time::Duration::from_millis(300),
    ));
}

/// The Vestige logo next to the name. The image is decorative (empty `alt`): the name is the
/// text, so screen readers say "Vestige" once.
#[component]
pub(crate) fn Wordmark() -> impl IntoView {
    view! {
        <span class="brand" translate="no">
            <img class="brand-mark" src="images/vestige-mark.png" alt="" width="34" height="34" />
            <span class="wordmark">"Vestige"</span>
        </span>
    }
}

/// FR / EN switch. Saves the choice.
#[component]
pub(crate) fn LanguageSwitch() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let choose = move |locale: Locale| {
        tr.locale.set(locale);
        spawn_local(async move {
            if ipc::set_locale(locale.tag()).await.is_err() {
                errors.save_failed();
            }
        });
    };
    let button = move |locale: Locale, short: &'static str, name_key: &'static str| {
        view! {
            <button
                type="button"
                class="seg-btn"
                class:active=move || tr.locale.get() == locale
                aria-pressed=move || (tr.locale.get() == locale).to_string()
                aria-label=move || tr.t(name_key)
                lang=locale.tag()
                on:click=move |_| choose(locale)
            >
                {short}
            </button>
        }
    };
    view! {
        <div class="segmented" role="group" aria-label=move || tr.t("lang-label")>
            {button(Locale::FrCa, "FR", "lang-fr")}
            {button(Locale::EnCa, "EN", "lang-en")}
        </div>
    }
}

/// A save or a load that failed. The main shell shows it as a banner, so a failure is never
/// silent (a switch that looks "on" while nothing was saved would be worse than an error).
#[derive(Clone, Copy)]
pub(crate) struct Errors(pub(crate) RwSignal<Option<&'static str>>);

impl Errors {
    /// The shared error banner, or a detached one on screens without the main shell.
    pub(crate) fn get() -> Self {
        use_context::<Self>().unwrap_or_else(|| Self(RwSignal::new(None)))
    }

    pub(crate) fn save_failed(self) {
        self.0.set(Some("error-save"));
    }

    pub(crate) fn load_failed(self) {
        self.0.set(Some("error-load"));
    }

    /// Passes a loaded value through; reports a failed load.
    pub(crate) fn loaded<T, E>(self, result: Result<T, E>) -> Option<T> {
        result.inspect_err(|_| self.load_failed()).ok()
    }
}
