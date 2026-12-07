//! Home, the same page in both views (`docs/design/ui-v3.md`, section 12): the shared banners,
//! the latest result with Why? and the next step, then "Your information" with the one Check
//! (phone numbers, read offline; emails; then saved usernames after the one-time notice), and the
//! username and phone results in place.

pub(crate) mod format;
mod home;
mod info;
mod phones;
mod results;
mod usernames;

pub(crate) use home::password_key;
pub(crate) use results::password_message;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::scan::ScanResult;
use vestige_ipc::{IpcError, Profile};

use crate::app::{Errors, StatusCtx};
use crate::components::{PageFrame, focus_soon};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon};
use crate::ipc;
use home::HomeBody;
use usernames::UsernameCtl;

#[component]
pub(crate) fn Dashboard() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let profile = RwSignal::new(Profile::default());
    let scan = RwSignal::new(None::<ScanResult>);
    let scanning = RwSignal::new(false);
    let error = RwSignal::new(None::<IpcError>);
    let errors = Errors::get();
    let users = UsernameCtl::new(scan);
    let phones = RwSignal::new(Vec::<vestige_ipc::PhoneResult>::new());

    spawn_local(async move {
        if let Some(list) = errors.loaded(ipc::phone_results().await) {
            phones.set(list);
        }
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
    let blocker = Signal::derive(move || {
        profile
            .with(|p| info::check_blocker(p, scanning.get() || users.running(), demo(), offline()))
    });

    // Home's one Check: the phone numbers (read on this computer), the email addresses (or the
    // demo example), then the saved usernames (after the one-time notice). Usernames need the
    // network: not in demo or offline mode.
    let check = Callback::new(move |()| {
        if blocker.get_untracked().is_some() {
            return;
        }
        let p = profile.get_untracked();
        if is_phone_check(&p, demo()) {
            spawn_local(async move {
                match ipc::check_phones().await {
                    Ok(list) => phones.set(list),
                    Err(err) => error.set(Some(err)),
                }
            });
        }
        if p.emails.is_empty() && p.usernames.is_empty() && !demo() {
            return;
        }
        let is_demo = demo();
        let with_users = !p.usernames.is_empty() && !is_demo && !offline();
        if !is_demo && p.emails.is_empty() {
            users.check_profile();
            return;
        }
        scanning.set(true);
        error.set(None);
        spawn_local(async move {
            match ipc::run_scan(None).await {
                Ok(result) => {
                    scan.set(Some(result));
                    // The result is above the Check button: move to it.
                    focus_soon("home-headline");
                    if with_users {
                        users.check_profile();
                    }
                }
                Err(err) => error.set(Some(err)),
            }
            scanning.set(false);
        });
    });

    view! {
        <PageFrame title="simple-nav-home" purpose="page-purpose-home">
            <div class="stack home">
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
                <HomeBody profile=profile scan=scan users=users check=check blocker=blocker phones=phones />
            </div>
        </PageFrame>
    }
}

/// Check reads the phone numbers when there are some (demo: the demo number).
fn is_phone_check(profile: &Profile, demo: bool) -> bool {
    demo || !profile.phones.is_empty()
}
