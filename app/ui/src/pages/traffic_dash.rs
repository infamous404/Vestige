//! The parts of the My computer dashboard (Traffic): the two-way chart, "Where it goes" with
//! its bundled world map, "Services", "What happened" and "Get more detail".
//!
//! Everything here draws what the backend already watched; nothing reads the system or the
//! network. The map is bundled (`app/ui/data/world-map.tsv`, Natural Earth, public domain).

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::connections::Os;
use vestige_core::traffic::{
    CaptureLibrary, CountryTraffic, EventKind, NPCAP_LINK_ID, NPCAP_URL, Point, ServiceTraffic,
    TrafficEvent,
};

use super::connections::{country_name, pills};
use super::dashboard::format::time_only;
use crate::app::StatusCtx;
use crate::display::AdvancedOnly;
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

const MAP: &str = include_str!("../../data/world-map.tsv");
const MAP_W: u32 = 900;
const MAP_H: u32 = 355;

fn size(tr: Tr, bytes: u64) -> String {
    tr.with(|i| i.size(bytes))
}

/// The computer's data over time: received above the line, sent below, on one scale, with the
/// words for both (never colour alone) and a text equivalent.
pub(super) fn chart(tr: Tr, timeline: &[Point], bar_secs: u64) -> impl IntoView + use<> {
    const W: f64 = 600.0;
    const H: f64 = 140.0;
    const MID: f64 = H / 2.0;
    let max_in = timeline.iter().map(|p| p.received).max().unwrap_or(0);
    let max_out = timeline.iter().map(|p| p.sent).max().unwrap_or(0);
    let max = max_in.max(max_out);
    let width = W / vestige_core::traffic::VIEW_BARS as f64;
    #[allow(clippy::cast_precision_loss)]
    let height = |v: u64| {
        if max == 0 {
            0.0
        } else {
            (v as f64 / max as f64 * (MID - 3.0)).max(if v > 0 { 1.5 } else { 0.0 })
        }
    };
    let bars = timeline
        .iter()
        .enumerate()
        .map(|(i, p)| {
            #[allow(clippy::cast_precision_loss)]
            let x = i as f64 * width + 1.0;
            let w = (width - 2.0).max(1.0);
            let up = height(p.received);
            let down = height(p.sent);
            view! {
                <rect class="traffic-bar-in" x=x y=MID - up width=w height=up rx="1.5" />
                <rect class="traffic-bar-out" x=x y=MID width=w height=down rx="1.5" />
            }
        })
        .collect_view();
    let label = tr.t_strings(
        "traffic-chart-label",
        &[("received", size(tr, max_in)), ("sent", size(tr, max_out))],
    );
    view! {
        <div class="traffic-legend" aria-hidden="true">
            <span><i class="swatch swatch-in"></i>{tr.t("traffic-chart-received")}</span>
            <span><i class="swatch swatch-out"></i>{tr.t("traffic-chart-sent")}</span>
        </div>
        <svg class="traffic-chart" viewBox=format!("0 0 {W} {H}") role="img" aria-label=label>
            {bars}
            <line class="trend-grid" x1="0" y1=MID x2=W y2=MID />
        </svg>
        <p class="subtle small">
            {tr.t_strings("traffic-chart-caption", &[("secs", bar_secs.to_string())])}
        </p>
    }
}

/// How strongly a country is coloured: by its number of servers (the list gives the numbers).
fn level(servers: u32) -> &'static str {
    match servers {
        0 => "0",
        1 => "1",
        2..=4 => "2",
        _ => "3",
    }
}

/// The bundled world map with the watched countries filled. Small countries can be missing
/// at this scale; the list next to it is the text equivalent and names them all.
fn world_map(tr: Tr, countries: &[CountryTraffic]) -> impl IntoView + use<> {
    let label = tr.t_counts("traffic-map-label", &[("count", countries.len() as u64)]);
    let paths = MAP
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .map(|(code, d)| {
            let found = countries.iter().find(|c| c.country.code == code);
            let lvl = level(found.map_or(0, |c| c.servers));
            let title = found.map(|c| {
                format!(
                    "{} · {}",
                    country_name(tr, &c.country),
                    tr.t_counts("traffic-servers-count", &[("count", u64::from(c.servers))])
                )
            });
            view! {
                <path d=d data-level=lvl>
                    {title.map(|t| view! { <title>{t}</title> })}
                </path>
            }
        })
        .collect_view();
    view! {
        <svg class="world-map" viewBox=format!("0 0 {MAP_W} {MAP_H}") role="img" aria-label=label>
            {paths}
        </svg>
    }
}

/// "Where it goes": the map and the countries, the most servers first.
pub(super) fn where_card(
    tr: Tr,
    countries: Memo<Vec<CountryTraffic>>,
    bytes: Memo<bool>,
) -> impl IntoView {
    view! {
        <section class="card dash-card dash-wide" aria-labelledby="traffic-where-title">
            <h2 id="traffic-where-title">{move || tr.t("traffic-where-title")}</h2>
            {move || {
                countries.with(|list| {
                    if list.is_empty() {
                        return view! { <p class="muted">{tr.t("traffic-where-empty")}</p> }.into_any();
                    }
                    let rows = list
                        .iter()
                        .map(|c| {
                            let mut line = tr.t_counts(
                                "traffic-where-line",
                                &[
                                    ("servers", u64::from(c.servers)),
                                    ("programs", u64::from(c.programs)),
                                ],
                            );
                            if bytes.get() {
                                line.push_str(" · ");
                                line.push_str(&tr.t_strings(
                                    "traffic-data",
                                    &[
                                        ("received", size(tr, c.received.unwrap_or(0))),
                                        ("sent", size(tr, c.sent.unwrap_or(0))),
                                    ],
                                ));
                            }
                            view! {
                                <li>
                                    <span class="map-key" data-level=level(c.servers) aria-hidden="true"></span>
                                    <strong>{country_name(tr, &c.country)}</strong>
                                    <span class="subtle">{line}</span>
                                </li>
                            }
                        })
                        .collect_view();
                    view! {
                        <div class="where-grid">
                            {world_map(tr, list)}
                            <ul class="plain-list where-list">{rows}</ul>
                        </div>
                    }
                        .into_any()
                })
            }}
            <p class="subtle small">{move || tr.t("traffic-where-note")}</p>
            <p class="subtle small">{move || tr.t("traffic-map-credit")}</p>
        </section>
    }
}

/// "Services": the servers by well-known port (Advanced only, like every card here but the
/// chart).
pub(super) fn services_card(
    tr: Tr,
    services: Memo<Vec<ServiceTraffic>>,
    bytes: Memo<bool>,
) -> impl IntoView {
    view! {
        <AdvancedOnly>
        <section class="card dash-card" aria-labelledby="traffic-services-title">
            <h2 id="traffic-services-title">{move || tr.t("traffic-services-title")}</h2>
            {move || {
                services.with(|list| {
                    if list.is_empty() {
                        return view! { <p class="muted">{tr.t("traffic-where-empty")}</p> }.into_any();
                    }
                    let rows = list
                        .iter()
                        .map(|s| {
                            let ports = s.ports.iter().map(u16::to_string).collect::<Vec<_>>().join(", ");
                            let mut line = tr.t_counts(
                                "traffic-where-line",
                                &[
                                    ("servers", u64::from(s.servers)),
                                    ("programs", u64::from(s.programs)),
                                ],
                            );
                            if bytes.get() {
                                line.push_str(" · ");
                                line.push_str(&tr.t_strings(
                                    "traffic-data",
                                    &[
                                        ("received", size(tr, s.received.unwrap_or(0))),
                                        ("sent", size(tr, s.sent.unwrap_or(0))),
                                    ],
                                ));
                            }
                            view! {
                                <li>
                                    <strong>{tr.t(s.service.message_id())}</strong>
                                    <span class="subtle">{line}</span>
                                    <span class="subtle small mono">
                                        {tr.t_strings("traffic-service-ports", &[("ports", ports)])}
                                    </span>
                                </li>
                            }
                        })
                        .collect_view();
                    view! { <ul class="plain-list service-list">{rows}</ul> }.into_any()
                })
            }}
            <p class="subtle small">{move || tr.t("traffic-services-note")}</p>
        </section>
        </AdvancedOnly>
    }
}

/// Which events "What happened" lists (Advanced, local).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EventFilter {
    All,
    First,
    Country,
    Look,
}

impl EventFilter {
    const ALL: [Self; 4] = [Self::All, Self::First, Self::Country, Self::Look];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "traffic-filter-all",
            Self::First => "traffic-filter-first",
            Self::Country => "traffic-filter-country",
            Self::Look => "traffic-filter-look",
        }
    }

    fn matches(self, kind: EventKind) -> bool {
        match self {
            Self::All => true,
            Self::First => kind == EventKind::FirstTime,
            Self::Country => kind == EventKind::NewCountry,
            Self::Look => kind == EventKind::WorthALook,
        }
    }
}

fn event_text(tr: Tr, e: &TrafficEvent) -> String {
    let program = e
        .program
        .clone()
        .unwrap_or_else(|| tr.t("conn-unidentified-name"));
    match e.kind {
        EventKind::FirstTime => tr.t_strings("traffic-event-first", &[("program", program)]),
        EventKind::WorthALook => tr.t_strings("traffic-event-look", &[("program", program)]),
        EventKind::NewCountry => tr.t_strings(
            "traffic-event-country",
            &[
                (
                    "country",
                    e.country
                        .as_ref()
                        .map_or_else(|| tr.t("conn-place-unknown"), |c| country_name(tr, c)),
                ),
                ("program", program),
            ],
        ),
    }
}

/// "What happened": first time on the internet, a new country, worth a look; newest first.
pub(super) fn events_card(
    tr: Tr,
    events: Memo<Vec<TrafficEvent>>,
    filter: RwSignal<EventFilter>,
) -> impl IntoView {
    view! {
        <section class="card dash-card" aria-labelledby="traffic-events-title">
            <h2 id="traffic-events-title">{move || tr.t("traffic-events-title")}</h2>
            {pills(tr, "traffic-filter", &EventFilter::ALL, EventFilter::message_id, filter)}
            {move || {
                let locale = tr.locale.get();
                let f = filter.get();
                let rows: Vec<_> = events.with(|all| {
                    all.iter()
                        .filter(|e| f.matches(e.kind))
                        .map(|e| {
                            let (shape, class) = match e.kind {
                                EventKind::WorthALook => (Icon::Warning, "event event-look"),
                                EventKind::FirstTime => (Icon::Sparkles, "event"),
                                EventKind::NewCountry => (Icon::Globe, "event"),
                            };
                            view! {
                                <li class=class>
                                    <time class="subtle mono">{time_only(e.at, locale)}</time>
                                    {icon(shape)}
                                    <span>{event_text(tr, e)}</span>
                                </li>
                            }
                        })
                        .collect()
                });
                if rows.is_empty() {
                    view! { <p class="muted">{tr.t("traffic-events-none")}</p> }.into_any()
                } else {
                    view! { <ol class="plain-list event-list">{rows}</ol> }.into_any()
                }
            }}
        </section>
    }
}

/// The Linux commands that install libpcap, per family of systems (not translated: code).
const LINUX_COMMANDS: [(&str, &str); 4] = [
    (
        "traffic-more-linux-ubuntu-new",
        "sudo apt install libpcap0.8t64",
    ),
    (
        "traffic-more-linux-ubuntu-old",
        "sudo apt install libpcap0.8",
    ),
    ("traffic-more-linux-fedora", "sudo dnf install libpcap"),
    ("traffic-more-linux-arch", "sudo pacman -S libpcap"),
];

/// "Get more detail" (Advanced): what a capture library adds, how to install it yourself, and
/// the Settings switch. Vestige never installs, downloads or bundles one. Only checks whether
/// the library's file exists (nothing is loaded or read from the network).
#[component]
pub(super) fn MoreDetail(os: Signal<Os>) -> impl IntoView {
    let tr = use_tr();
    let library = RwSignal::new(None::<CaptureLibrary>);
    spawn_local(async move {
        if let Ok(found) = ipc::capture_library().await {
            library.try_set(found);
        }
    });
    let opted_in = move || {
        use_context::<StatusCtx>().is_some_and(|StatusCtx(st)| {
            st.with(|st| st.as_ref().is_some_and(|st| st.traffic_capture))
        })
    };
    let switch = move || tr.t("settings-capture");
    view! {
        <section class="card dash-card dash-wide more-detail" aria-labelledby="traffic-more-title">
            <h2 id="traffic-more-title">{icon(Icon::Sparkles)} {move || tr.t("traffic-more-title")}</h2>
            <p>{move || tr.t("traffic-more-body")}</p>
            <ul class="plain-list check-list">
                <li>{icon(Icon::Check)} <span>{move || tr.t("traffic-more-1")}</span></li>
                <li>{icon(Icon::Check)} <span>{move || tr.t("traffic-more-2")}</span></li>
                <li>{icon(Icon::Check)} <span>{move || tr.t("traffic-more-3")}</span></li>
            </ul>
            <p class="callout" role="note">{move || tr.t("traffic-more-never")}</p>
            {move || match library.get() {
                Some(found) => {
                    let key = match found {
                        CaptureLibrary::Npcap => "settings-capture-npcap",
                        CaptureLibrary::Libpcap => "settings-capture-libpcap",
                    };
                    view! {
                        <p><strong>{tr.t(key)}</strong></p>
                        {(!opted_in())
                            .then(|| view! { <p>{tr.t_strings("traffic-more-turn-on", &[("switch", switch())])}</p> })}
                    }
                        .into_any()
                }
                None if os.get() == Os::Linux => view! {
                    <p>{tr.t("traffic-more-linux")}</p>
                    <dl class="command-list">
                        {LINUX_COMMANDS
                            .iter()
                            .map(|(label, command)| {
                                view! {
                                    <dt>{tr.t(label)}</dt>
                                    <dd><code class="command">{*command}</code></dd>
                                }
                            })
                            .collect_view()}
                    </dl>
                    <p class="subtle">{tr.t_strings("traffic-more-then", &[("switch", switch())])}</p>
                }
                .into_any(),
                None => view! {
                    <p>{tr.t("traffic-more-windows")}</p>
                    {super::practices::leave_link(
                        tr,
                        NPCAP_LINK_ID.to_owned(),
                        "Npcap".to_owned(),
                        |_| NPCAP_URL.to_owned(),
                        "traffic-more-open",
                    )}
                    <p class="subtle">{tr.t_strings("traffic-more-then", &[("switch", switch())])}</p>
                }
                .into_any(),
            }}
            <p class="subtle small">{move || tr.t("settings-capture-admin")}</p>
        </section>
    }
}
