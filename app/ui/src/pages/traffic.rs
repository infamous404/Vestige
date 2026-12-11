//! Traffic tab of My computer (`docs/design/traffic.md`): which programs use the internet, to
//! where, and how much, live, while the person watches.
//!
//! Nothing is read before "Start watching": the backend starts only from [`start_watching`],
//! which needs a [`WatchClick`] made from a click (guard test). Watching goes on across the
//! My computer tabs and stops when the page is left ([`TrafficState::new`] stops it on
//! cleanup). What was watched lives in the backend's memory and in this page's state only.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::connections::{Os, Tag};
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::traffic::{Activity, DayProgram, ProgramTraffic, SavedDay, TrafficView};
use vestige_ipc::{TrafficStatus, TrafficStop};

use super::connections::{country_name, place_text, tag_note_text, tag_view};
use super::dashboard::format::{date_time, day as format_day};
use crate::app::StatusCtx;
use crate::display::{AdvancedOnly, SimpleOnly};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

/// The top bar shows "Watching traffic" while this is on (provided by the shell).
#[derive(Debug, Clone, Copy)]
pub(crate) struct TrafficWatching(pub(crate) RwSignal<bool>);

/// How often the page asks the backend for the view while watching (local IPC only).
const POLL: std::time::Duration =
    std::time::Duration::from_secs(vestige_core::traffic::SAMPLE_SECS);

/// Proof that the person clicked "Start watching" or "Start again". Made only here.
pub(crate) struct WatchClick(());

impl WatchClick {
    fn clicked(_click: &leptos::ev::MouseEvent) -> Self {
        Self(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Now,
    Look,
    First,
}

impl Filter {
    const ALL: [Self; 4] = [Self::All, Self::Now, Self::Look, Self::First];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "traffic-filter-all",
            Self::Now => "traffic-filter-now",
            Self::Look => "traffic-filter-look",
            Self::First => "traffic-filter-first",
        }
    }

    fn matches(self, p: &ProgramTraffic) -> bool {
        match self {
            Self::All => true,
            Self::Now => p.open_now > 0,
            Self::Look => p.worth_a_look,
            Self::First => p.first_time,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sort {
    Activity,
    Data,
    Name,
}

impl Sort {
    const ALL: [Self; 3] = [Self::Activity, Self::Data, Self::Name];

    fn message_id(self) -> &'static str {
        match self {
            Self::Activity => "traffic-sort-activity",
            Self::Data => "traffic-sort-data",
            Self::Name => "traffic-sort-name",
        }
    }
}

/// The tab's state, owned by the My computer page so watching survives a tab change.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TrafficState {
    watching: RwSignal<bool>,
    stopped: RwSignal<Option<TrafficStop>>,
    revision: RwSignal<u64>,
    view: RwSignal<Option<TrafficView>>,
    starting: RwSignal<bool>,
    failed: RwSignal<bool>,
    search: RwSignal<String>,
    filter: RwSignal<Filter>,
    sort: RwSignal<Sort>,
    events: RwSignal<super::traffic_dash::EventFilter>,
    /// Rows the person opened or closed (the list is rebuilt at every reading).
    choices: RwSignal<std::collections::HashMap<String, bool>>,
}

impl TrafficState {
    /// Signals, the poll while watching, and the stop when the page is left.
    pub(crate) fn new() -> Self {
        let s = Self {
            watching: RwSignal::new(false),
            stopped: RwSignal::new(None),
            revision: RwSignal::new(0),
            view: RwSignal::new(None),
            starting: RwSignal::new(false),
            failed: RwSignal::new(false),
            search: RwSignal::new(String::new()),
            filter: RwSignal::new(Filter::All),
            sort: RwSignal::new(Sort::Activity),
            events: RwSignal::new(super::traffic_dash::EventFilter::All),
            choices: RwSignal::new(std::collections::HashMap::new()),
        };
        let top = use_context::<TrafficWatching>();
        Effect::new(move |_| {
            if let Some(TrafficWatching(t)) = top {
                t.set(s.watching.get());
            }
        });
        if let Ok(handle) = set_interval_with_handle(
            move || {
                if s.watching.get_untracked() {
                    let since = s.revision.get_untracked();
                    spawn_local(async move {
                        if let Ok(status) = ipc::traffic_status(since).await {
                            s.apply(status);
                        }
                    });
                }
            },
            POLL,
        ) {
            on_cleanup(move || handle.clear());
        }
        // Leaving My computer stops watching and drops what was watched.
        on_cleanup(move || {
            if let Some(TrafficWatching(t)) = top {
                t.try_set(false);
            }
            if s.watching.try_get_untracked().unwrap_or(false) {
                spawn_local(async move {
                    let _ = ipc::traffic_stop().await;
                });
            }
        });
        s
    }

    fn apply(self, status: TrafficStatus) {
        self.watching.try_set(status.watching);
        self.stopped.try_set(status.stopped);
        self.revision.try_set(status.revision);
        if let Some(v) = status.view {
            self.view.try_set(Some(v));
        }
    }
}

/// "Start watching" or "Start again": the only place that starts reading.
fn start_watching(_click: WatchClick, s: TrafficState) {
    s.starting.set(true);
    s.failed.set(false);
    s.view.set(None);
    s.choices.set(Default::default());
    spawn_local(async move {
        match ipc::traffic_start().await {
            Ok(status) => s.apply(status),
            Err(_) => {
                s.failed.try_set(true);
            }
        }
        s.starting.try_set(false);
    });
}

/// "Stop": drops everything watched, here and in the backend.
fn stop_watching(s: TrafficState) {
    s.watching.set(false);
    s.view.set(None);
    s.stopped.set(None);
    spawn_local(async move {
        let _ = ipc::traffic_stop().await;
    });
}

fn size(tr: Tr, bytes: u64) -> String {
    tr.with(|i| i.size(bytes))
}

/// The activity as a word and a shape (0 to 3 filled bars), never colour alone.
fn activity_view(tr: Tr, a: Activity) -> impl IntoView {
    let (key, filled) = match a {
        Activity::Idle => ("traffic-activity-idle", 0),
        Activity::Quiet => ("traffic-activity-quiet", 1),
        Activity::Active => ("traffic-activity-active", 2),
        Activity::Busy => ("traffic-activity-busy", 3),
    };
    view! {
        <span class="activity">
            <span class="activity-bars" aria-hidden="true">
                {(0..3).map(|i| view! { <i class:on=i < filled></i> }).collect_view()}
            </span>
            {tr.t(key)}
        </span>
    }
}

/// The activity timeline of one program (the last readings, oldest first): one bar per reading,
/// its height the activity level, with the counts as its text equivalent.
fn strip(tr: Tr, recent: Vec<Activity>) -> impl IntoView {
    let count = |a: Activity| recent.iter().filter(|&&r| r == a).count() as u64;
    let seconds = recent.len() as u64 * vestige_core::traffic::SAMPLE_SECS;
    let label = tr.t_counts(
        "traffic-strip-label",
        &[
            ("seconds", seconds),
            ("busy", count(Activity::Busy)),
            ("active", count(Activity::Active)),
            ("quiet", count(Activity::Quiet)),
        ],
    );
    view! {
        <span class="activity-strip" role="img" aria-label=label.clone() title=label>
            {recent
                .into_iter()
                .map(|a| {
                    let level = match a {
                        Activity::Idle => "0",
                        Activity::Quiet => "1",
                        Activity::Active => "2",
                        Activity::Busy => "3",
                    };
                    view! { <i data-level=level></i> }
                })
                .collect_view()}
        </span>
    }
}

/// The program's countries, approximate, in the order first seen.
fn countries(tr: Tr, p: &ProgramTraffic) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for s in &p.servers {
        if let Some(c) = s.place.as_ref().and_then(|pl| pl.country.as_ref()) {
            let name = country_name(tr, c);
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// A program's row key: the same program keeps its row (and its open or closed state) from
/// one reading to the next.
fn row_key(p: &ProgramTraffic) -> String {
    format!("{:?}|{:?}", p.name, p.path)
}

/// The rows of `keys`, keyed, so a reading updates the text of each row instead of rebuilding
/// the list.
fn rows(
    tr: Tr,
    s: TrafficState,
    keys: impl Fn() -> Vec<String> + Send + Sync + 'static,
    programs: Memo<Vec<ProgramTraffic>>,
    os: Memo<Os>,
    advanced: Signal<bool>,
    bytes: Memo<bool>,
) -> impl IntoView {
    view! {
        <ul class="conn-list">
            <For
                each=keys
                key=String::clone
                children=move |key| program_view(tr, s, key, programs, os, advanced, bytes)
            />
        </ul>
    }
}

/// One program: name, activity, first time; data (Linux) or connections (Windows); countries.
/// Advanced opens the details: tag, folder, servers. Each part follows the latest reading.
fn program_view(
    tr: Tr,
    s: TrafficState,
    key: String,
    programs: Memo<Vec<ProgramTraffic>>,
    os: Memo<Os>,
    advanced: Signal<bool>,
    bytes: Memo<bool>,
) -> impl IntoView {
    let p = {
        let key = key.clone();
        Memo::new(move |_| programs.with(|all| all.iter().find(|p| row_key(p) == key).cloned()))
    };
    let choice = s.choices.with_untracked(|c| c.get(&key).copied());
    // The same for the whole watch: with the opt-in, "first time" means "first time ever seen".
    let first_help = if s
        .view
        .with_untracked(|v| v.as_ref().is_some_and(|v| v.overview.remembers))
    {
        "traffic-first-time-ever-help"
    } else {
        "traffic-first-time-help"
    };
    let remember = move |ev: leptos::ev::Event| {
        use wasm_bindgen::JsCast as _;
        if let Some(el) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let open = el.has_attribute("open");
            s.choices.update_untracked(|c| {
                c.insert(key.clone(), open);
            });
        }
    };
    let flag = move |f: fn(&ProgramTraffic) -> bool| p.with(|p| p.as_ref().is_some_and(f));
    let name = Memo::new(move |_| p.with(|p| p.as_ref().and_then(|p| p.name.clone())));
    let path = Memo::new(move |_| p.with(|p| p.as_ref().and_then(|p| p.path.clone())));
    let tag = Memo::new(move |_| p.with(|p| p.as_ref().map_or(Tag::NotOnList, |p| p.tag)));
    let activity =
        Memo::new(move |_| p.with(|p| p.as_ref().map_or(Activity::Idle, |p| p.activity)));
    let recent =
        Memo::new(move |_| p.with(|p| p.as_ref().map(|p| p.recent.clone()).unwrap_or_default()));
    let servers =
        Memo::new(move |_| p.with(|p| p.as_ref().map(|p| p.servers.clone()).unwrap_or_default()));
    let more = Memo::new(move |_| {
        p.with(|p| {
            p.as_ref().map_or(0, |p| {
                p.servers_total.saturating_sub(p.servers.len() as u32)
            })
        })
    });
    let measure = move || {
        p.with(|p| {
            let Some(p) = p else { return String::new() };
            if bytes.get() {
                tr.t_strings(
                    "traffic-data",
                    &[
                        ("received", size(tr, p.received.unwrap_or(0))),
                        ("sent", size(tr, p.sent.unwrap_or(0))),
                    ],
                )
            } else {
                tr.t_strings(
                    "traffic-connections",
                    &[
                        ("open", p.open_now.to_string()),
                        ("new", p.new_connections.to_string()),
                    ],
                )
            }
        })
    };
    let places = Memo::new(move |_| {
        p.with(|p| {
            let names = p.as_ref().map(|p| countries(tr, p)).unwrap_or_default();
            (!names.is_empty()).then(|| {
                tr.t_strings(
                    "traffic-countries",
                    &[("names", tr.with(|i| i.list(&names)))],
                )
            })
        })
    });
    let note = move || {
        p.with(|p| {
            p.as_ref()
                .filter(|p| p.tag == Tag::TakeALook)
                .and_then(|p| p.note)
                .map(|n| tag_note_text(tr, n))
        })
    };
    view! {
        <li>
            <details
                class="conn-row"
                class:conn-row-check=move || flag(|p| p.worth_a_look)
                prop:open=move || choice.unwrap_or_else(|| advanced.get())
                on:toggle=remember
            >
                <summary>
                    <span class="conn-name">
                        <strong>{move || name.get().unwrap_or_else(|| tr.t("conn-unidentified-name"))}</strong>
                        <span class="subtle">{measure}</span>
                    </span>
                    {move || activity_view(tr, activity.get())}
                    {move || {
                        flag(|p| p.first_time)
                            .then(|| {
                                view! {
                                    <span class="badge badge-neutral" title=tr.t(first_help)>
                                        {icon(Icon::Sparkles)}
                                        {tr.t("traffic-first-time-tag")}
                                    </span>
                                }
                            })
                    }}
                </summary>
                <div class="conn-details">
                    {move || places.get().map(|t| view! { <p>{t}</p> })}
                    {move || {
                        flag(|p| p.worth_a_look && p.tag != Tag::TakeALook)
                            .then(|| view! { <p class="conn-note">{tr.t("traffic-large-upload")}</p> })
                    }}
                    {move || note().map(|n| view! { <p class="conn-note">{n}</p> })}
                    <AdvancedOnly>
                        <p>{move || tag_view(tr, tag.get(), os.get())}</p>
                        {move || strip(tr, recent.get())}
                        <p class="subtle mono">
                            {move || path.get().unwrap_or_else(|| tr.t("conn-details-folder-unknown"))}
                        </p>
                        <h3 class="small-heading">{move || tr.t("traffic-servers-title")}</h3>
                        <ul class="plain-list traffic-servers">
                            {move || {
                                let locale = tr.locale.get();
                                servers
                                    .get()
                                    .into_iter()
                                    .map(|s| server_view(tr, &s, locale))
                                    .collect_view()
                            }}
                        </ul>
                        {move || {
                            let more = more.get();
                            (more > 0)
                                .then(|| {
                                    view! {
                                        <p class="subtle small">
                                            {tr.t_strings("traffic-servers-more", &[("count", more.to_string())])}
                                        </p>
                                    }
                                })
                        }}
                    </AdvancedOnly>
                </div>
            </details>
        </li>
    }
}

/// One server of a program (Advanced): address, place, open now, first and last seen, data.
fn server_view(
    tr: Tr,
    s: &vestige_core::traffic::ServerTraffic,
    locale: vestige_i18n::Locale,
) -> impl IntoView + use<> {
    let addr = match s.address {
        std::net::IpAddr::V6(v6) => format!("[{v6}]:{}", s.port),
        std::net::IpAddr::V4(v4) => format!("{v4}:{}", s.port),
    };
    let data = s.sent.zip(s.received).map(|(sent, received)| {
        tr.t_strings(
            "traffic-data",
            &[("received", size(tr, received)), ("sent", size(tr, sent))],
        )
    });
    let times = tr.t_strings(
        "traffic-server-times",
        &[
            ("first", date_time(s.first_seen, locale)),
            ("last", date_time(s.last_seen, locale)),
        ],
    );
    let name = s.name.clone();
    view! {
        <li>
            {name.map(|n| view! { <strong class="server-name">{n}</strong> " · " })}
            <span class="mono">{addr}</span>
            " · "
            {place_text(tr, s.place.as_ref())}
            {s.open_now.then(|| view! { " · " <strong>{tr.t("traffic-server-open")}</strong> })}
            <br />
            <span class="subtle small">
                {times}
                {data.map(|d| format!(" · {d}"))}
            </span>
        </li>
    }
}

/// Expert mode: where packet capture stands, as counts (Advanced).
fn capture_card(tr: Tr, c: vestige_core::traffic::CaptureView, os: Os) -> impl IntoView + use<> {
    use vestige_core::traffic::CaptureState;
    let state = match c.state {
        CaptureState::Starting => Some("traffic-capture-starting"),
        CaptureState::Running => None,
        CaptureState::NotLoaded => Some("traffic-capture-not-loaded"),
        CaptureState::NoAdapter => Some("traffic-capture-no-adapter"),
        CaptureState::NeedsRights => Some("traffic-capture-needs-rights"),
        CaptureState::Failed => Some("traffic-capture-failed"),
    };
    let running = c.state == CaptureState::Running;
    view! {
        <section class="card" aria-labelledby="traffic-capture-title">
            <h2 id="traffic-capture-title">{tr.t("traffic-capture-title")}</h2>
            {c.recorded.then(|| view! { <p class="banner banner-info" role="note">{tr.t("traffic-capture-recorded")}</p> })}
            {state.map(|id| view! { <p>{tr.t(id)}</p> })}
            {running.then(|| view! {
                <p>{tr.t_counts("traffic-capture-packets", &[("count", c.packets)])}</p>
                <p>
                    {tr.t_strings(
                        "traffic-capture-data",
                        &[("received", size(tr, c.received)), ("sent", size(tr, c.sent))],
                    )}
                </p>
                <p>{tr.t_counts("traffic-capture-names", &[("count", u64::from(c.names))])}</p>
            })}
            <p class="subtle">{tr.t("traffic-capture-sees")}</p>
            <p class="subtle">{tr.t("traffic-capture-names-note")}</p>
            {(os == Os::Windows).then(|| view! { <p class="subtle">{tr.t("traffic-capture-windows")}</p> })}
        </section>
    }
}

fn sorted(mut programs: Vec<ProgramTraffic>, sort: Sort) -> Vec<ProgramTraffic> {
    match sort {
        // The backend's order: worth a look first, then the busiest.
        Sort::Activity => {}
        Sort::Data => programs.sort_by_key(|p| {
            std::cmp::Reverse(
                p.sent.unwrap_or(0) + p.received.unwrap_or(0) + u64::from(p.new_connections),
            )
        }),
        Sort::Name => programs.sort_by(|a, b| {
            a.name
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b.name.as_deref().unwrap_or("").to_lowercase())
        }),
    }
    programs
}

/// A row of filter pills (the same look as the other Advanced filters).
fn pills<F: Copy + PartialEq + Send + Sync + 'static>(
    tr: Tr,
    label: &'static str,
    all: &[F],
    message_id: fn(F) -> &'static str,
    current: RwSignal<F>,
) -> impl IntoView {
    super::connections::pills(tr, label, all, message_id, current)
}

/// The watched view. Built once: each part redraws only when its own data changed, so the
/// search box keeps its focus, folds stay open and the live headline is announced only when
/// its words change.
fn watching_view(tr: Tr, s: TrafficState, advanced: Signal<bool>) -> impl IntoView {
    let saving = Memo::new(move |_| {
        use_context::<StatusCtx>().is_some_and(|StatusCtx(st)| {
            st.with(|st| {
                st.as_ref()
                    .is_some_and(|st| !st.demo && (st.traffic_keep_days > 0 || st.traffic_remember))
            })
        })
    });
    let pick = move |f: fn(&TrafficView) -> bool| s.view.with(|v| v.as_ref().is_some_and(f));
    let os = Memo::new(move |_| s.view.with(|v| v.as_ref().map_or(Os::Windows, |v| v.os)));
    let bytes = Memo::new(move |_| pick(|v| v.bytes_per_program));
    let capped = Memo::new(move |_| pick(|v| v.capped));
    let capture = Memo::new(move |_| s.view.with(|v| v.as_ref().and_then(|v| v.capture)));
    let total = Memo::new(move |_| s.view.with(|v| v.as_ref().and_then(|v| v.total)));
    let timeline = Memo::new(move |_| {
        s.view.with(|v| {
            v.as_ref()
                .map(|v| (v.timeline.clone(), v.bar_secs))
                .unwrap_or_default()
        })
    });
    let programs = Memo::new(move |_| {
        s.view
            .with(|v| v.as_ref().map(|v| v.programs.clone()).unwrap_or_default())
    });
    // Simple: only the programs worth a look.
    let look = Memo::new(move |_| {
        programs.with(|all| {
            all.iter()
                .filter(|p| p.worth_a_look)
                .map(row_key)
                .collect::<Vec<_>>()
        })
    });
    let countries = Memo::new(move |_| {
        s.view
            .with(|v| v.as_ref().map(|v| v.countries.clone()).unwrap_or_default())
    });
    let services = Memo::new(move |_| {
        s.view
            .with(|v| v.as_ref().map(|v| v.services.clone()).unwrap_or_default())
    });
    let events = Memo::new(move |_| {
        s.view
            .with(|v| v.as_ref().map(|v| v.events.clone()).unwrap_or_default())
    });
    let list = move |keys: Box<dyn Fn() -> Vec<String> + Send + Sync>| {
        rows(tr, s, keys, programs, os, advanced, bytes)
    };
    // Advanced: the rows that pass the search and the filter, in the chosen order.
    let shown = Memo::new(move |_| {
        let needle = s.search.get().trim().to_lowercase();
        let filter = s.filter.get();
        let matching: Vec<ProgramTraffic> = programs.with(|all| {
            all.iter()
                .filter(|p| filter.matches(p))
                .filter(|p| {
                    needle.is_empty()
                        || p.name
                            .as_deref()
                            .is_some_and(|n| n.to_lowercase().contains(&needle))
                })
                .cloned()
                .collect()
        });
        sorted(matching, s.sort.get())
            .iter()
            .map(row_key)
            .collect::<Vec<_>>()
    });
    view! {
        <section class="card" aria-labelledby="traffic-computer-title">
            <h2 id="traffic-computer-title">{move || tr.t("traffic-computer-title")}</h2>
            <p>
                {move || match total.get() {
                    Some(t) => tr.t_strings(
                        "traffic-total",
                        &[("received", size(tr, t.received)), ("sent", size(tr, t.sent))],
                    ),
                    None => tr.t("traffic-total-wait"),
                }}
            </p>
            {move || {
                timeline
                    .with(|(points, secs)| {
                        (!points.is_empty()).then(|| super::traffic_dash::chart(tr, points, *secs))
                    })
            }}
            <p class="subtle small">{move || tr.t("traffic-chart-whole")}</p>
            <AdvancedOnly>
                <p class="subtle small">{move || tr.t("traffic-total-note")}</p>
            </AdvancedOnly>
            {move || {
                capture
                    .get()
                    .filter(|c| !c.recorded)
                    .map(|_| view! { <p class="subtle">{tr.t("traffic-capture-on")}</p> })
            }}
        </section>
        <SimpleOnly>
            <section class="card" aria-labelledby="traffic-look-title">
                <h2 id="traffic-look-title">{move || tr.t("traffic-look-title")}</h2>
                <Show
                    when=move || look.with(|l| !l.is_empty())
                    fallback=move || view! { <p class="muted">{move || tr.t("traffic-look-none")}</p> }
                >
                    {list(Box::new(move || look.get()))}
                </Show>
            </section>
        </SimpleOnly>
        <AdvancedOnly>
            <section class="card" aria-labelledby="traffic-programs-title">
                <h2 id="traffic-programs-title">{move || tr.t("traffic-programs-title")}</h2>
                <Show
                    when=move || programs.with(|p| !p.is_empty())
                    fallback=move || view! { <p class="muted">{move || tr.t("traffic-empty")}</p> }
                >
                    <div class="list-tools">
                        <label class="visually-hidden" for="traffic-search">
                            {move || tr.t("conn-search")}
                        </label>
                        <input
                            id="traffic-search"
                            class="input"
                            type="search"
                            autocomplete="off"
                            spellcheck="false"
                            placeholder=move || tr.t("conn-search")
                            prop:value=move || s.search.get()
                            on:input=move |ev| s.search.set(event_target_value(&ev))
                        />
                        {pills(tr, "traffic-filter", &Filter::ALL, Filter::message_id, s.filter)}
                        {pills(tr, "traffic-sort", &Sort::ALL, Sort::message_id, s.sort)}
                    </div>
                    {list(Box::new(move || shown.get()))}
                    {move || shown.with(Vec::is_empty).then(|| view! { <p class="muted">{tr.t("filter-no-match")}</p> })}
                </Show>
                {move || {
                    (!bytes.get())
                        .then(|| view! { <p class="subtle small">{tr.t("traffic-programs-activity")}</p> })
                }}
                {move || capped.get().then(|| view! { <p class="subtle">{tr.t("traffic-capped")}</p> })}
            </section>
            <div class="dash-grid">
                {super::traffic_dash::where_card(tr, countries, bytes)}
                {super::traffic_dash::services_card(tr, services, bytes)}
                {super::traffic_dash::events_card(tr, events, s.events)}
            </div>
            {move || capture.get().map(|c| capture_card(tr, c, os.get()))}
        </AdvancedOnly>
        <section class="card" aria-labelledby="traffic-limits-title">
            <h2 id="traffic-limits-title" class="visually-hidden">{move || tr.t("traffic-limits-title")}</h2>
            <p class="conn-approximate">
                {icon(Icon::Info)}
                <span>
                    {move || tr.t(if os.get() == Os::Linux { "traffic-limits-linux" } else { "traffic-limits-windows" })}
                </span>
            </p>
            <p class="conn-approximate">{icon(Icon::Info)} <span>{move || tr.t("conn-approximate")}</span></p>
            <p class="subtle">{move || tr.t("traffic-memory")}</p>
            {move || {
                saving
                    .get()
                    .then(|| view! { <p class="subtle">{tr.t("traffic-memory-saved")}</p> })
            }}
            <p class="subtle">{move || tr.t("conn-attribution")}</p>
        </section>
    }
}

/// The Traffic tab.
#[component]
pub(crate) fn TrafficSection(
    state: TrafficState,
    os: Signal<Os>,
    advanced: Signal<bool>,
) -> impl IntoView {
    let tr = use_tr();
    let s = state;
    let start = move |click: leptos::ev::MouseEvent| start_watching(WatchClick::clicked(&click), s);
    let minutes = Memo::new(move |_| {
        s.view.with(|v| {
            v.as_ref()
                .map_or(0, |v| v.last_at.saturating_sub(v.started_at) / 60)
        })
    });
    // "Detailed" only while packet capture (expert mode) really runs.
    let detailed = Memo::new(move |_| {
        s.view.with(|v| {
            v.as_ref()
                .and_then(|v| v.capture)
                .is_some_and(|c| c.state == vestige_core::traffic::CaptureState::Running)
        })
    });
    let overview = Memo::new(move |_| {
        s.view
            .with(|v| v.as_ref().map(|v| v.overview).unwrap_or_default())
    });
    let lines = Memo::new(move |_| {
        let o = overview.get();
        tr.with(|i| i.explain_lines(Subject::Traffic(&o)))
    });
    let waiting = Memo::new(move |_| overview.get().readings < 2);
    view! {
        <Show
            when=move || s.watching.get() || s.view.with(Option::is_some) || s.starting.get()
            fallback=move || {
                view! {
                    <section class="card" aria-labelledby="traffic-ask-title">
                        <h2 id="traffic-ask-title">{move || tr.t("traffic-ask-title")}</h2>
                        <p>{move || tr.t("traffic-ask-body")}</p>
                        <p>
                            {move || {
                                tr.t(if os.get() == Os::Linux { "traffic-ask-linux" } else { "traffic-ask-windows" })
                            }}
                        </p>
                        <p class="subtle">
                            {move || {
                                let keeps = use_context::<StatusCtx>().is_some_and(|StatusCtx(st)| {
                                    st.with(|st| st.as_ref().is_some_and(|st| !st.demo && st.traffic_keep_days > 0))
                                });
                                tr.t(if keeps { "traffic-ask-private-saved" } else { "traffic-ask-private" })
                            }}
                        </p>
                        {move || {
                            s.failed
                                .get()
                                .then(|| {
                                    view! {
                                        <p class="banner banner-danger" role="alert">
                                            {icon(Icon::Warning)} <span>{tr.t("traffic-error")}</span>
                                        </p>
                                    }
                                })
                        }}
                        <div class="actions">
                            <button type="button" class="btn btn-primary btn-main" on:click=start>
                                {move || tr.t("traffic-start")}
                            </button>
                        </div>
                    </section>
                }
            }
        >
            {move || {
                s.view
                    .with(|v| v.as_ref().is_some_and(|v| v.demo))
                    .then(|| {
                        view! {
                            <p class="banner banner-warning" role="note">
                                {icon(Icon::Sparkles)} <span>{tr.t("conn-demo")}</span>
                            </p>
                        }
                    })
            }}
            // The dashboard's top bar: Start or Stop, time watching, the detail level, and one
            // plain sentence (then the other lines).
            <section class="card dash-bar" aria-labelledby="traffic-summary-title">
                <h2 id="traffic-summary-title" class="visually-hidden">{move || tr.t("traffic-summary-title")}</h2>
                <div class="dash-bar-row">
                    {move || {
                        if s.watching.get() {
                            view! {
                                <span class="watching" role="status">
                                    <span class="watching-dot" aria-hidden="true"></span>
                                    {move || tr.t_strings("traffic-watching", &[("minutes", minutes.get().to_string())])}
                                </span>
                            }
                                .into_any()
                        } else {
                            view! { <span class="subtle">{tr.t("traffic-stopped")}</span> }.into_any()
                        }
                    }}
                    <span class="badge badge-neutral" title=move || tr.t("traffic-detail-help")>
                        {move || tr.t(if detailed.get() { "traffic-detail-detailed" } else { "traffic-detail-basic" })}
                    </span>
                    <span class="dash-bar-action">
                        {move || {
                            if s.watching.get() {
                                view! {
                                    <button type="button" class="btn btn-outline" on:click=move |_| stop_watching(s)>
                                        <span>{tr.t("traffic-stop")}</span>
                                    </button>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <button type="button" class="btn btn-primary" on:click=start>
                                        {icon(Icon::Refresh)}
                                        <span>{tr.t("traffic-again")}</span>
                                    </button>
                                }
                                    .into_any()
                            }
                        }}
                    </span>
                </div>
                <Show
                    when=move || !waiting.get()
                    fallback=move || {
                        view! {
                            <p class="loading-line" role="status">
                                <span class="spinner" aria-hidden="true"></span>
                                {move || tr.t("traffic-waiting")}
                            </p>
                        }
                    }
                >
                    <p class="simple-headline" aria-live="polite">
                        {move || lines.with(|l| l.first().cloned().unwrap_or_default())}
                    </p>
                    <div class="explain-lines">
                        {move || {
                            lines
                                .with(|l| l.iter().skip(1).cloned().collect::<Vec<_>>())
                                .into_iter()
                                .map(|l| view! { <p>{l}</p> })
                                .collect_view()
                        }}
                    </div>
                </Show>
            </section>
            {move || match s.stopped.get() {
                Some(TrafficStop::TimeLimit) => view! {
                    <p class="banner banner-info" role="status">
                        {icon(Icon::Info)} <span>{tr.t("traffic-stopped-limit")}</span>
                    </p>
                }
                .into_any(),
                Some(TrafficStop::Unavailable) => view! {
                    <p class="banner banner-danger" role="alert">
                        {icon(Icon::Warning)} <span>{tr.t("traffic-error")}</span>
                    </p>
                }
                .into_any(),
                None => ().into_any(),
            }}
            <Show when=move || s.view.with(Option::is_some)>
                {watching_view(tr, s, advanced)}
            </Show>
        </Show>
        <AdvancedOnly>
            <Show when=move || !detailed.get()>
                <super::traffic_dash::MoreDetail os=os />
            </Show>
        </AdvancedOnly>
        <PastDays />
    }
}

/// "Past days": the daily summaries the person chose to keep (Settings), or made-up ones in
/// demo mode. Read from the database when the tab opens and after each watch; nothing is read
/// from the system here.
#[component]
fn PastDays() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let shown = Memo::new(move |_| {
        status.with(|s| {
            s.as_ref()
                .is_some_and(|s| s.demo || s.traffic_keep_days > 0)
        })
    });
    let days = RwSignal::new(Vec::<SavedDay>::new());
    let watching = use_context::<TrafficWatching>().map(|TrafficWatching(w)| w);
    // Again after each watch ends, so the new summary shows.
    Effect::new(move |_| {
        let busy = watching.is_some_and(|w| w.get());
        if shown.get() && !busy {
            spawn_local(async move {
                if let Ok(saved) = ipc::traffic_days().await {
                    days.set(saved.days);
                }
            });
        }
    });
    let locale = move || tr.locale.get();
    // Advanced opens every day, like the other rows.
    let advanced = crate::display::use_advanced();
    view! {
        <Show when=move || shown.get()>
            <section class="card" aria-labelledby="traffic-days-title">
                <h2 id="traffic-days-title">{move || tr.t("traffic-days-title")}</h2>
                <p class="subtle">{move || tr.t("traffic-days-help")}</p>
                {move || days.with(Vec::is_empty).then(|| view! { <p class="muted">{tr.t("traffic-days-empty")}</p> })}
                <ul class="conn-list">
                    {move || {
                        days.get()
                            .into_iter()
                            .map(|day| {
                                let title = format!(
                                    "{} · {}",
                                    format_day(&day.day, locale()),
                                    tr.t_counts("traffic-day-programs", &[("count", day.programs.len() as u64)]),
                                );
                                view! {
                                    <li>
                                        <details class="conn-row" prop:open=move || advanced.get()>
                                            <summary>
                                                <span class="conn-name"><strong>{title}</strong></span>
                                            </summary>
                                            <ul class="conn-details">
                                                {day.programs.into_iter().map(|p| day_program(tr, p)).collect_view()}
                                            </ul>
                                        </details>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
            </section>
        </Show>
    }
}

fn day_program(tr: Tr, p: DayProgram) -> impl IntoView {
    let data = p.sent.zip(p.received).map(|(sent, received)| {
        tr.with(|i| {
            tr.t_strings(
                "traffic-data",
                &[("received", i.size(received)), ("sent", i.size(sent))],
            )
        })
    });
    let line = tr.t_strings(
        "traffic-day-line",
        &[
            ("new", p.new_connections.to_string()),
            ("servers", p.servers.to_string()),
        ],
    );
    let countries = (!p.countries.is_empty()).then(|| {
        let names = p
            .countries
            .iter()
            .map(|c| country_name(tr, c))
            .collect::<Vec<_>>()
            .join(", ");
        tr.t_strings("traffic-countries", &[("names", names)])
    });
    view! {
        <li>
            <strong>{p.program}</strong>
            {data.map(|t| view! { <p class="subtle">{t}</p> })}
            <p class="subtle">{line}</p>
            {countries.map(|t| view! { <p class="subtle">{t}</p> })}
        </li>
    }
}
