//! Home section: the username check (one-time notice, progress, Cancel) and its results in
//! place: confirmed profiles first, by group, with a details panel, uncertain sites listed apart
//! (never as found, never as clean), and every site with its outcome and a plain reason, so a
//! failure is never silent. Home's one **Check** starts the check of the saved usernames
//! (`UsernameCtl::check_profile`); Advanced's "Check a name once" checks one typed username
//! without saving it (memory only, not scored).

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::profile::{
    CheckStop, ProfileGroup, ProfileHit, ProfileScan, SiteCheck, SiteOutcome, UncertainReason,
};
use vestige_core::remediation::{ActionKind, Card};
use vestige_core::scan::ScanResult;
use vestige_ipc::{IpcError, Profile, UsernameCheckStatus};

use super::format::date_time;
use crate::app::{Errors, StatusCtx};
use crate::components::focus_soon;
use crate::display::{AdvancedOnly, SimpleOnly};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon, icon_with_class};
use crate::ipc;
use crate::pages::plan::card_view;

/// The verified cards that cover username-check sites, loaded once for the details panel.
#[derive(Clone, Copy)]
struct ProfileCards(RwSignal<Vec<Card>>);

/// How often the page asks for progress while a check runs.
const POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Group(ProfileGroup),
}

impl Filter {
    fn matches(self, hit: &ProfileHit) -> bool {
        match self {
            Self::All => true,
            Self::Group(g) => hit.group() == g,
        }
    }
}

/// What the notice's "Start the check" button starts.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pending {
    /// The profile's usernames (Home's Check): saved and scored.
    Profile,
    /// One typed username (Advanced, "Check a name once"): memory only.
    Once(String),
}

/// The username check's state on Home: one notice, one running check, shared by the Check
/// button, the one-off form and the results.
#[derive(Clone, Copy)]
pub(crate) struct UsernameCtl {
    check: RwSignal<UsernameCheckStatus>,
    scan: RwSignal<Option<ScanResult>>,
    once: RwSignal<Option<ProfileScan>>,
    error: RwSignal<Option<IpcError>>,
    show_notice: RwSignal<bool>,
    understood: RwSignal<bool>,
    pending: RwSignal<Option<Pending>>,
    status: RwSignal<Option<vestige_ipc::AppStatus>>,
}

impl UsernameCtl {
    /// Loads the one-off result and the check's state (a check may still be running after
    /// the page was left and opened again).
    pub(crate) fn new(scan: RwSignal<Option<ScanResult>>) -> Self {
        let StatusCtx(status) = expect_context::<StatusCtx>();
        let ctl = Self {
            check: RwSignal::new(UsernameCheckStatus::default()),
            scan,
            once: RwSignal::new(None),
            error: RwSignal::new(None),
            show_notice: RwSignal::new(false),
            understood: RwSignal::new(false),
            pending: RwSignal::new(None),
            status,
        };
        let errors = Errors::get();
        spawn_local(async move {
            if let Some(result) = errors.loaded(ipc::username_once_result().await) {
                ctl.once.set(result);
            }
            if let Some(s) = errors.loaded(ipc::username_check_status().await) {
                let running = s.running;
                ctl.check.set(s);
                if running {
                    ctl.poll();
                }
            }
        });
        ctl
    }

    pub(crate) fn running(self) -> bool {
        self.check.get().running
    }

    /// Checks the profile's usernames (after the one-time notice).
    pub(crate) fn check_profile(self) {
        self.ask(Pending::Profile);
    }

    fn sites(self) -> String {
        self.check.get().sites.to_string()
    }

    /// Asks for progress until the check ends, then loads the result (the saved one, or the
    /// one-off result kept in memory). Stops by itself if the page was left.
    fn poll(self) {
        set_timeout(
            move || {
                spawn_local(async move {
                    let Ok(status) = ipc::username_check_status().await else {
                        return;
                    };
                    let running = status.running;
                    let failed = status.error;
                    let is_once = status.once;
                    if self.check.try_set(status).is_some() {
                        return; // page closed
                    }
                    if running {
                        self.poll();
                    } else {
                        if let Some(err) = failed {
                            self.error.try_set(Some(err));
                        }
                        if is_once {
                            if let Ok(result) = ipc::username_once_result().await {
                                self.once.try_set(result);
                            }
                        } else if let Ok(latest) = ipc::latest_scan().await {
                            self.scan.try_set(latest);
                        }
                    }
                });
            },
            POLL,
        );
    }

    fn start(self, what: Pending) {
        self.error.set(None);
        spawn_local(async move {
            let started = match what {
                Pending::Profile => ipc::check_usernames().await,
                Pending::Once(name) => {
                    self.once.set(None);
                    ipc::check_username_once(name).await
                }
            };
            match started {
                Ok(()) => {
                    self.check.update(|c| c.running = true);
                    self.poll();
                }
                Err(err) => self.error.set(Some(err)),
            }
        });
    }

    /// The one-time notice comes first; it remembers what was asked.
    fn ask(self, what: Pending) {
        if self
            .status
            .get_untracked()
            .is_some_and(|s| s.username_notice_accepted)
        {
            self.start(what);
        } else {
            self.pending.set(Some(what));
            self.understood.set(false);
            self.show_notice.set(true);
            // The notice opens below the list: move there, so the click visibly did something.
            focus_soon("notice-title");
        }
    }
}

/// The one-time notice, the running check (progress, Cancel) and its error, in place.
#[component]
pub(crate) fn UsernameActivity(ctl: UsernameCtl) -> impl IntoView {
    let tr = use_tr();
    let check = ctl.check;
    let on_confirm = move |_| {
        spawn_local(async move {
            match ipc::accept_username_notice().await {
                Ok(new_status) => {
                    ctl.status.set(Some(new_status));
                    ctl.show_notice.set(false);
                    if let Some(what) = ctl.pending.get_untracked() {
                        ctl.pending.set(None);
                        ctl.start(what);
                    }
                }
                Err(err) => ctl.error.set(Some(err)),
            }
        });
    };
    let on_cancel = move |_| {
        spawn_local(async move {
            let _ = ipc::cancel_username_check().await;
        });
    };
    view! {
        <Show when=move || ctl.show_notice.get()>
            <section class="card notice-card" aria-labelledby="notice-title">
                <h2 id="notice-title" tabindex="-1">{move || tr.t("notice-title")}</h2>
                <p>{move || tr.t_strings("notice-body", &[("sites", ctl.sites())])}</p>
                <p class="subtle">{move || tr.t("notice-body-2")}</p>
                <label class="checkbox" id="notice-confirm-label">
                    <input
                        type="checkbox"
                        prop:checked=move || ctl.understood.get()
                        on:change=move |ev| ctl.understood.set(event_target_checked(&ev))
                    />
                    <span>{move || tr.t("notice-confirm")}</span>
                </label>
                <div class="btn-row">
                    <button
                        type="button"
                        class="btn btn-outline"
                        on:click=move |_| {
                            ctl.show_notice.set(false);
                            ctl.pending.set(None);
                            focus_soon("info-check");
                        }
                    >
                        {move || tr.t("notice-cancel")}
                    </button>
                    // Disabled until the box right above it is ticked.
                    <button
                        type="button"
                        class="btn btn-primary"
                        disabled=move || !ctl.understood.get()
                        aria-describedby="notice-confirm-label"
                        on:click=on_confirm
                    >
                        {move || tr.t("notice-start")}
                    </button>
                </div>
            </section>
        </Show>

        <Show when=move || ctl.running()>
            <section class="card progress-card" aria-live="polite">
                <h2>{move || tr.t("progress-title")}</h2>
                <progress
                    class="progress"
                    max=move || check.get().planned.max(1).to_string()
                    value=move || check.get().done.to_string()
                ></progress>
                <p class="subtle">
                    {move || {
                        let c = check.get();
                        tr.t_strings(
                            "progress-count",
                            &[("done", c.done.to_string()), ("planned", c.planned.to_string())],
                        )
                    }}
                </p>
                <p class="subtle">
                    {move || {
                        let c = check.get();
                        tr.t_strings(
                            "progress-outcomes",
                            &[("found", c.found.to_string()), ("uncertain", c.uncertain.to_string())],
                        )
                    }}
                </p>
                <div class="btn-row">
                    <button type="button" class="btn btn-outline" on:click=on_cancel>
                        {move || tr.t("profiles-cancel")}
                    </button>
                </div>
            </section>
        </Show>

        {move || {
            ctl.error
                .get()
                .map(|err| {
                    view! {
                        <p class="banner banner-danger" role="alert">
                            {icon(Icon::Warning)} <span>{tr.t(err.message_id())}</span>
                        </p>
                    }
                })
        }}
    }
}

/// Advanced, inside Your information: "Check a name once, without saving it", with its warning.
/// The result shows below, in memory only: not saved, not in the history, not scored.
#[component]
pub(crate) fn OnceCheck(ctl: UsernameCtl) -> impl IntoView {
    let tr = use_tr();
    let open = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let offline = move || ctl.status.get().is_some_and(|s| s.offline);
    let why_not = move || {
        if ctl.running() {
            Some("home-why-running")
        } else if offline() {
            Some("home-why-offline")
        } else {
            None
        }
    };
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        match vestige_ipc::normalize_username(&draft.get_untracked()) {
            Some(name) => ctl.ask(Pending::Once(name)),
            None => ctl.error.set(Some(IpcError::InvalidUsername)),
        }
    };
    view! {
        <button
            type="button"
            class="link-button"
            aria-expanded=move || open.get().to_string()
            aria-controls="once-form"
            on:click=move |_| open.update(|o| *o = !*o)
        >
            {move || tr.t("home-once-link")}
        </button>
        <Show when=move || open.get()>
            <form id="once-form" class="once-form" on:submit=on_submit>
                <p class="subtle small">{move || tr.t("once-help")}</p>
                <div class="add-row">
                    <input
                        id="once-username"
                        aria-label=move || tr.t("once-label")
                        class="input"
                        type="text"
                        autocomplete="off"
                        spellcheck="false"
                        maxlength="64"
                        placeholder=move || tr.t("once-label")
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                    <button
                        type="submit"
                        class="btn btn-outline btn-sm"
                        disabled=move || why_not().is_some()
                        aria-describedby="once-why"
                    >
                        {move || tr.t("once-button")}
                    </button>
                </div>
                <p id="once-why" class="reason" aria-live="polite">
                    {move || why_not().map(|key| tr.t(key))}
                </p>
            </form>
        </Show>
    }
}

/// The results in place: the one-off result (memory only), then the profile's username check.
#[component]
pub(crate) fn UsernameResults(ctl: UsernameCtl, profile: RwSignal<Profile>) -> impl IntoView {
    let tr = use_tr();
    let scan = ctl.scan;
    let filter = RwSignal::new(Filter::All);
    let selected = RwSignal::new(None::<(String, String)>);
    let cards = RwSignal::new(Vec::<Card>::new());
    // Site-list filters, kept when the lists re-render.
    let once_filter = RwSignal::new(OutcomeFilter::All);
    let sites_filter = RwSignal::new(OutcomeFilter::All);
    let once_search = RwSignal::new(String::new());
    let sites_search = RwSignal::new(String::new());
    let errors = Errors::get();
    provide_context(ProfileCards(cards));
    spawn_local(async move {
        if let Some(c) = errors.loaded(ipc::profile_cards().await) {
            cards.set(c);
        }
    });
    let demo = move || {
        ctl.status.get().is_some_and(|s| s.demo)
            || scan.with(|s| s.as_ref().is_some_and(|s| s.demo))
    };
    let profiles = move || scan.with(|s| s.as_ref().and_then(|s| s.profiles.clone()));

    view! {
        {move || {
            ctl.once
                .get()
                .map(|scan| {
                    view! {
                        <section class="card" aria-labelledby="once-result-title">
                            <h2 id="once-result-title">{tr.t("once-result-title")}</h2>
                            {stopped_banner(tr, scan.stopped)}
                            {site_list(tr, scan, once_filter, once_search)}
                            <p class="attribution">{tr.t("attribution-wmn")}</p>
                        </section>
                    }
                })
        }}

        {move || {
            profiles()
                .map(|p| {
                    // Demo results are fake: never compare them with the real profile.
                    let current_users =
                        if demo() { 0 } else { profile.with(|pr| pr.usernames.len()) };
                    results(tr, p, current_users, filter, selected, sites_filter, sites_search)
                })
        }}
    }
}

/// Advanced, under Your information: what the username list is and what it leaves out.
#[component]
pub(crate) fn UsernameListFacts(ctl: UsernameCtl) -> impl IntoView {
    let tr = use_tr();
    view! {
        <AdvancedOnly>
            <p class="subtle small">
                {move || tr.t_strings("profiles-about", &[("sites", ctl.sites())])}
                " "
                {move || tr.t("profiles-archived")}
            </p>
            <p class="subtle small">
                {move || {
                    let c = ctl.check.get();
                    let e = c.excluded;
                    tr.t_strings(
                        "profiles-list-technical",
                        &[
                            ("dataset", c.dataset.clone()),
                            ("broken", e.broken.to_string()),
                            ("post", e.post.to_string()),
                            ("headers", e.headers.to_string()),
                            ("http", e.http.to_string()),
                            ("challenge", e.challenge.to_string()),
                        ],
                    )
                }}
            </p>
        </AdvancedOnly>
    }
}

fn results(
    tr: Tr,
    p: ProfileScan,
    current_users: usize,
    filter: RwSignal<Filter>,
    selected: RwSignal<Option<(String, String)>>,
    sites_filter: RwSignal<OutcomeFilter>,
    sites_search: RwSignal<String>,
) -> impl IntoView {
    let found: Vec<ProfileHit> = p.found().cloned().collect();
    // Advanced opens the site-by-site list; Simple keeps it folded.
    let advanced = crate::display::use_advanced();
    let all_sites = p.clone();
    let site_count_all = p.results.len() as u64;
    let uncertain: Vec<ProfileHit> = p.uncertain().cloned().collect();
    let checked_at = p.checked_at;
    let site_count = p.sites;
    let stopped = p.stopped;
    // Results only ever cover current usernames, so fewer tallies means some are new.
    let new_usernames = current_users > p.usernames.len();
    let count = {
        let found = found.clone();
        move |f: Filter| found.iter().filter(|h| f.matches(h)).count()
    };
    let pills: Vec<(Filter, &'static str, usize)> = std::iter::once((Filter::All, "profiles-all"))
        .chain(
            ProfileGroup::ALL
                .into_iter()
                .map(|g| (Filter::Group(g), g.message_id())),
        )
        .map(|(f, key)| (f, key, count(f)))
        .collect();
    let found = StoredValue::new(found);
    let shown = move || {
        found.with_value(|all| {
            all.iter()
                .filter(|h| filter.get().matches(h))
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let current = move || {
        let list = shown();
        let key = selected.get();
        list.iter()
            .find(|h| {
                key.as_ref()
                    .is_some_and(|(s, u)| *s == h.site && *u == h.user_ref)
            })
            .or_else(|| list.first())
            .cloned()
    };

    view! {
        <section class="card profiles-card" aria-labelledby="profiles-title">
            <h2 id="profiles-title">{move || tr.t("card-profiles-title")}</h2>
            <p class="subtle small">
                {move || {
                    tr.t_strings(
                        "profiles-checked",
                        &[
                            ("when", date_time(checked_at, tr.locale.get())),
                            ("sites", site_count.to_string()),
                        ],
                    )
                }}
            </p>
            {new_usernames
                .then(|| {
                    view! {
                        <p class="banner banner-info" role="note">
                            {icon(Icon::Info)} <span>{move || tr.t("profiles-new-usernames")}</span>
                        </p>
                    }
                })}
            {stopped_banner(tr, stopped)}
            <SimpleOnly>
                <p class="simple-line">
                    {move || {
                        let n = found.with_value(Vec::len) as u64;
                        tr.t_counts("simple-username-found", &[("count", n)])
                    }}
                </p>
            </SimpleOnly>
            <AdvancedOnly>
            <div class="filters" role="group" aria-labelledby="profiles-title">
                {pills
                    .clone()
                    .into_iter()
                    .map(|(f, key, n)| {
                        view! {
                            <button
                                type="button"
                                class="filter-pill"
                                class:active=move || filter.get() == f
                                aria-pressed=move || (filter.get() == f).to_string()
                                on:click=move |_| filter.set(f)
                            >
                                {move || tr.t(key)}
                                <span class="count">{n}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            </AdvancedOnly>
            {move || {
                let list = shown();
                if list.is_empty() {
                    return view! { <p class="empty-note">{tr.t("profiles-none-found")}</p> }
                        .into_any();
                }
                view! {
                    <div class="profiles-layout">
                        <div class="profile-list">
                            {list
                                .into_iter()
                                .map(|h| {
                                    let key = StoredValue::new((h.site.clone(), h.user_ref.clone()));
                                    let is_selected = move || {
                                        key.with_value(|(site, user)| {
                                            current()
                                                .is_some_and(|c| c.site == *site && c.user_ref == *user)
                                        })
                                    };
                                    view! {
                                        <button
                                            type="button"
                                            class="profile-row"
                                            class:selected=is_selected
                                            aria-pressed=move || is_selected().to_string()
                                            on:click=move |_| selected.set(Some(key.get_value()))
                                        >
                                            <span class="site-icon">{icon(Icon::Globe)}</span>
                                            <span class="who">
                                                <strong>{h.site.clone()}</strong>
                                                <span>
                                                    {if h.sensitive {
                                                        h.username.clone()
                                                    } else {
                                                        format!("{} · {}", tr.t(h.group().message_id()), h.username)
                                                    }}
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
                                            <span class="link">
                                                {icon_with_class(Icon::ChevronRight, "icon icon-sm")}
                                            </span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                        {move || current().map(|h| details(tr, h))}
                    </div>
                }
                    .into_any()
            }}
            {(!uncertain.is_empty()).then(|| uncertain_list(tr, uncertain))}
            {(!all_sites.results.is_empty())
                .then(|| {
                    let all_sites = all_sites.clone();
                    view! {
                        <AdvancedOnly>
                        <details class="uncertain" prop:open=move || advanced.get()>
                            <summary>
                                {move || {
                                    tr.t_counts(
                                        "sites-every",
                                        &[("count", site_count_all)],
                                    )
                                }}
                            </summary>
                            {site_list(tr, all_sites.clone(), sites_filter, sites_search)}
                        </details>
                        </AdvancedOnly>
                    }
                })}
            // The WhatsMyName credit is in the attributions right below the results.
        </section>
    }
}

/// The banner of a check that ended early.
fn stopped_banner(tr: Tr, stopped: Option<CheckStop>) -> Option<impl IntoView> {
    stopped.map(|s| {
        let key = match s {
            CheckStop::Cancelled => "profiles-stopped-cancelled",
            CheckStop::Offline => "profiles-stopped-offline",
        };
        view! {
            <p class="banner banner-warning" role="status">
                {icon(Icon::Warning)} <span>{move || tr.t(key)}</span>
            </p>
        }
    })
}

/// Outcome filter of the per-site list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutcomeFilter {
    All,
    Found,
    NotFound,
    Error,
    Skipped,
}

impl OutcomeFilter {
    const ALL: [Self; 5] = [
        Self::All,
        Self::Found,
        Self::Error,
        Self::Skipped,
        Self::NotFound,
    ];

    fn matches(self, outcome: &SiteOutcome) -> bool {
        match self {
            Self::All => true,
            Self::Found => *outcome == SiteOutcome::Found,
            Self::NotFound => *outcome == SiteOutcome::NotFound,
            Self::Error => matches!(outcome, SiteOutcome::Error { .. }),
            Self::Skipped => matches!(outcome, SiteOutcome::Skipped { .. }),
        }
    }

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "profiles-all",
            Self::Found => "outcome-found",
            Self::NotFound => "outcome-not-found",
            Self::Error => "outcome-error",
            Self::Skipped => "outcome-skipped",
        }
    }
}

/// Order in the list: found, errors, skipped, then not found; by site name within each.
fn outcome_rank(outcome: &SiteOutcome) -> u8 {
    match outcome {
        SiteOutcome::Found => 0,
        SiteOutcome::Error { .. } => 1,
        SiteOutcome::Skipped { .. } => 2,
        SiteOutcome::NotFound => 3,
    }
}

/// Every site of a check with its outcome and, for errors and skipped sites, a plain reason
/// (HTTP status codes only with "Technical details"). Found sites show their public profile
/// address as text. Approximate, never proof.
/// `filter` lives outside the list, so a re-render (language change, new result) keeps it.
fn site_list(
    tr: Tr,
    scan: ProfileScan,
    filter: RwSignal<OutcomeFilter>,
    search: RwSignal<String>,
) -> impl IntoView {
    // Simple: the found sites by name and how many could not be checked (never "clean").
    let found_names: Vec<String> = scan
        .results
        .iter()
        .filter(|r| r.outcome == SiteOutcome::Found)
        .map(|r| r.site.clone())
        .collect();
    let not_checked = scan
        .results
        .iter()
        .filter(|r| matches!(r.outcome, SiteOutcome::Error { .. }))
        .count() as u64;
    let mut rows: Vec<(SiteCheck, Option<String>)> = scan
        .results
        .iter()
        .map(|r| {
            let url = scan
                .hits
                .iter()
                .find(|h| h.site == r.site && h.user_ref == r.user_ref)
                .map(|h| h.url.clone());
            (r.clone(), url)
        })
        .collect();
    rows.sort_by(|(a, _), (b, _)| {
        (outcome_rank(&a.outcome), a.site.to_lowercase())
            .cmp(&(outcome_rank(&b.outcome), b.site.to_lowercase()))
    });
    let counts: Vec<(OutcomeFilter, usize)> = OutcomeFilter::ALL
        .into_iter()
        .map(|f| {
            (
                f,
                rows.iter().filter(|(r, _)| f.matches(&r.outcome)).count(),
            )
        })
        .collect();
    let rows = StoredValue::new(rows);
    let found_count = found_names.len() as u64;
    let found_list = tr.with(|i| i.list(&found_names));
    view! {
        <SimpleOnly>
            <p class="simple-line">{tr.t_counts("simple-username-found", &[("count", found_count)])}</p>
            {(found_count > 0).then(|| view! { <p>{found_list.clone()}</p> })}
            {(not_checked > 0)
                .then(|| {
                    view! {
                        <p class="note">
                            {tr.t_counts("simple-username-not-checked", &[("count", not_checked)])}
                        </p>
                    }
                })}
        </SimpleOnly>
        <AdvancedOnly>
        <div class="list-tools">
            <label class="visually-hidden" for="sites-search">{move || tr.t("sites-search")}</label>
            <input
                    id="sites-search"
                    class="input"
                    type="search"
                    autocomplete="off"
                    spellcheck="false"
                    placeholder=move || tr.t("sites-search")
                    prop:value=move || search.get()
                    on:input=move |ev| search.set(event_target_value(&ev))
                />
        </div>
        <div class="filters" role="group" aria-label=move || tr.t("sites-filter")>
            {counts
                .clone()
                .into_iter()
                .map(|(f, n)| {
                    view! {
                        <button
                            type="button"
                            class="filter-pill"
                            class:active=move || filter.get() == f
                            aria-pressed=move || (filter.get() == f).to_string()
                            on:click=move |_| filter.set(f)
                        >
                            {move || tr.t(f.message_id())}
                            <span class="count">{n}</span>
                        </button>
                    }
                })
                .collect_view()}
        </div>
        <ul class="site-list">
            {move || {
                let f = filter.get();
                let needle = search.get().trim().to_lowercase();
                rows.with_value(|all| {
                    all.iter()
                        .filter(|(r, _)| f.matches(&r.outcome))
                        .filter(|(r, _)| needle.is_empty() || r.site.to_lowercase().contains(&needle))
                        .map(|(r, url)| site_row(tr, r.clone(), url.clone()))
                        .collect_view()
                })
            }}
        </ul>
        </AdvancedOnly>
        <p class="note">{move || tr.t("sites-approximate")}</p>
    }
}

fn site_row(tr: Tr, r: SiteCheck, url: Option<String>) -> impl IntoView {
    let (tag_class, label) = match r.outcome {
        SiteOutcome::Found => ("tag tag-danger", "outcome-found"),
        SiteOutcome::NotFound => ("tag", "outcome-not-found"),
        SiteOutcome::Error { .. } => ("tag tag-warning", "outcome-error"),
        SiteOutcome::Skipped { .. } => ("tag", "outcome-skipped"),
    };
    let reason = match r.outcome {
        SiteOutcome::Error { reason, .. } => Some(tr.t(reason.message_id())),
        SiteOutcome::Skipped { reason } => Some(tr.t(reason.message_id())),
        SiteOutcome::Found | SiteOutcome::NotFound => None,
    };
    let code = match r.outcome {
        SiteOutcome::Error {
            http_status: Some(code),
            ..
        } => Some(tr.t_strings("sites-http-status", &[("code", code.to_string())])),
        _ => None,
    };
    let found_url = (r.outcome == SiteOutcome::Found).then_some(url).flatten();
    view! {
        <li class="site-row">
            <span class="site-name">
                <strong>{r.site}</strong>
                <span class="subtle small">
                    {tr.t(ProfileGroup::for_category(&r.category).message_id())}
                </span>
            </span>
            <span class=tag_class>{tr.t(label)}</span>
            {reason.map(|text| view! { <span class="site-reason subtle small">{text}</span> })}
            {code
                .map(|text| {
                    view! {
                        <AdvancedOnly>
                            <code class="site-code">{text.clone()}</code>
                        </AdvancedOnly>
                    }
                })}
            {found_url.map(|u| view! { <code class="profile-url site-url">{u}</code> })}
        </li>
    }
}

/// Details of one confirmed profile.
fn details(tr: Tr, h: ProfileHit) -> impl IntoView {
    // The verified card for this site, if Vestige has one.
    let card = use_context::<ProfileCards>().and_then(|c| {
        c.0.with(|cards| {
            cards
                .iter()
                .find(|c| c.wmn_sites.contains(&h.site))
                .cloned()
        })
    });
    let group = h.group().message_id();
    view! {
        <aside class="card card-raised details-panel" aria-label=h.site.clone()>
            <h3>{h.site.clone()}</h3>
            <div class="tags">
                {if h.sensitive {
                    view! { <span class="tag tag-danger">{tr.t("profiles-sensitive-tag")}</span> }
                        .into_any()
                } else {
                    view! { <span class="tag">{move || tr.t(group)}</span> }.into_any()
                }}
            </div>
            <p class="subtle">{move || tr.t("profiles-possible-match")}</p>
            <p class="section-label">{move || tr.t("profiles-risk-title")}</p>
            <div class="risk-item">
                <p>{move || tr.t("profiles-risk-public")}</p>
            </div>
            {h
                .sensitive
                .then(|| {
                    view! {
                        <div class="risk-item">
                            <p>{tr.t("profiles-risk-sensitive")}</p>
                        </div>
                    }
                })}
            <p class="section-label">{move || tr.t("profiles-steps-title")}</p>
            {match card {
                // A card checked against the site's official help pages.
                Some(card) => {
                    card_view(tr, card, &[ActionKind::Privacy, ActionKind::Delete]).into_any()
                }
                // No card for this site: general advice only, never a guessed menu path.
                None => {
                    view! {
                        <div class="step-item">
                            <p>{move || tr.t("profiles-step-generic")}</p>
                        </div>
                        <div class="step-item">
                            <p>{move || tr.t("profiles-step-generic-delete")}</p>
                        </div>
                    }
                        .into_any()
                }
            }}
            <p class="section-label">{move || tr.t("profiles-url")}</p>
            <code class="profile-url">{h.url.clone()}</code>
        </aside>
    }
}

/// Sites without a clear answer, grouped by reason.
fn uncertain_list(tr: Tr, hits: Vec<ProfileHit>) -> impl IntoView {
    let total = hits.len() as u64;
    // Advanced opens the list; Simple keeps it folded (its count is always shown).
    let advanced = crate::display::use_advanced();
    let groups: Vec<(UncertainReason, Vec<String>)> = UncertainReason::ALL
        .into_iter()
        .filter_map(|reason| {
            let mut sites: Vec<String> = hits
                .iter()
                .filter(|h| h.uncertain_reason() == Some(reason))
                .map(|h| h.site.clone())
                .collect();
            sites.dedup();
            (!sites.is_empty()).then_some((reason, sites))
        })
        .collect();
    view! {
        <details class="uncertain" prop:open=move || advanced.get()>
            <summary>
                {move || tr.t_counts("profiles-uncertain-title", &[("count", total)])}
            </summary>
            <p class="subtle">{move || tr.t("profiles-uncertain-help")}</p>
            {groups
                .into_iter()
                .map(|(reason, sites)| {
                    view! {
                        <p class="section-label">{move || tr.t(reason.message_id())}</p>
                        <ul class="tags">
                            {sites
                                .into_iter()
                                .map(|s| view! { <li class="tag">{s}</li> })
                                .collect_view()}
                        </ul>
                    }
                })
                .collect_view()}
        </details>
    }
}
