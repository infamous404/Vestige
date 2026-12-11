//! My connections page: a live snapshot of which programs are connected to other computers,
//! the "Is this normal?" summary (through the `Explainer`), and one row per program.
//!
//! Nothing is read until the person asks (owner's rule, 2026-11-21): the page first explains
//! what it looks at and offers "Look at my computer". See [`UserAsked`] and [`read_now`].
//!
//! The snapshot lives only in this page's state: it is dropped when the user leaves the page.
//! Addresses, ports, process numbers and folders show only with "Advanced".

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::connections::{
    Bucket, ConnectionsReport, Country, Encryption, Network, Os, Place, ProgramRow, Protection,
    Reach, Tag, TagNote, WifiStatus,
};
use vestige_core::explain::{Explainer as _, Subject};
use vestige_i18n::Locale;

use super::dashboard::format::date_time;
use crate::app::{Errors, StatusCtx};
use crate::components::{PageFrame, SectionTabs};
use crate::display::{AdvancedOnly, SimpleOnly};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

pub(super) fn tag_view(tr: Tr, tag: Tag, os: Os) -> impl IntoView {
    // Green for programs on the list, neutral grey for "not on the list yet", amber only for a
    // real anomaly. Never "dangerous".
    let (key, class, check) = match tag {
        Tag::TakeALook => ("conn-tag-take-a-look", "badge badge-medium", false),
        Tag::NotOnList => ("conn-tag-not-on-list", "badge badge-neutral", false),
        Tag::Unidentified => ("conn-tag-unidentified", "badge badge-neutral", false),
        Tag::System => (
            match os {
                Os::Windows => "conn-tag-system-windows",
                Os::Linux => "conn-tag-system-linux",
            },
            "badge badge-known",
            true,
        ),
        Tag::Known => ("conn-tag-known", "badge badge-known", true),
    };
    view! { <span class=class>{check.then(|| icon(Icon::Check))} {tr.t(key)}</span> }
}

/// Advanced only: which programs the list shows (local, reset when leaving the page).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TagFilter {
    All,
    TakeALook,
    NotOnList,
    Known,
    System,
}

impl TagFilter {
    const ALL: [Self; 5] = [
        Self::All,
        Self::TakeALook,
        Self::NotOnList,
        Self::Known,
        Self::System,
    ];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "filter-all",
            Self::TakeALook => "conn-tag-take-a-look",
            Self::NotOnList => "conn-tag-not-on-list",
            Self::Known => "conn-tag-known",
            Self::System => "conn-filter-system",
        }
    }

    fn matches(self, tag: Tag) -> bool {
        match self {
            Self::All => true,
            Self::TakeALook => tag == Tag::TakeALook,
            Self::NotOnList => matches!(tag, Tag::NotOnList | Tag::Unidentified),
            Self::Known => tag == Tag::Known,
            Self::System => tag == Tag::System,
        }
    }
}

/// Advanced only: internet, local network, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReachFilter {
    All,
    Internet,
    Local,
}

impl ReachFilter {
    const ALL: [Self; 3] = [Self::All, Self::Internet, Self::Local];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "filter-all",
            Self::Internet => "conn-filter-internet",
            Self::Local => "conn-filter-local",
        }
    }

    fn matches(self, row: &ProgramRow) -> bool {
        match self {
            Self::All => true,
            Self::Internet => row.internet > 0,
            Self::Local => row.local_network > 0,
        }
    }
}

/// A row of filter pills (Advanced), the same look as the username results.
pub(super) fn pills<F: Copy + PartialEq + Send + Sync + 'static>(
    tr: Tr,
    label: &'static str,
    all: &[F],
    message_id: fn(F) -> &'static str,
    current: RwSignal<F>,
) -> impl IntoView {
    let buttons = all
        .iter()
        .copied()
        .map(|f| {
            view! {
                <button
                    type="button"
                    class="filter-pill"
                    class:active=move || current.get() == f
                    aria-pressed=move || (current.get() == f).to_string()
                    on:click=move |_| current.set(f)
                >
                    {move || tr.t(message_id(f))}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="filters" role="group" aria-label=move || tr.t(label)>
            {buttons}
        </div>
    }
}

/// Simple: one plain sentence when the protection is clearly fine or clearly missing.
fn simple_wifi_key(status: WifiStatus) -> Option<&'static str> {
    match status {
        WifiStatus::Connected {
            protection: Some(p),
            ..
        } => match p {
            Protection::Open => Some("simple-wifi-open"),
            Protection::Wpa2Personal
            | Protection::Wpa2Enterprise
            | Protection::Wpa3Personal
            | Protection::Wpa3Enterprise => Some("simple-wifi-fine"),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn country_name(tr: Tr, c: &Country) -> String {
    match tr.locale.get_untracked() {
        Locale::FrCa => c.name.fr.clone(),
        Locale::EnCa => c.name.en.clone(),
    }
}

fn network_text(tr: Tr, n: &Network) -> String {
    let asn = tr.t_strings("conn-asn", &[("asn", n.asn.to_string())]);
    if n.owner.is_empty() {
        asn
    } else {
        format!("{} ({asn})", n.owner)
    }
}

/// "Canada · Example Cloud Inc. (AS64500)", or "Country unknown".
pub(super) fn place_text(tr: Tr, place: Option<&Place>) -> String {
    let country = place
        .and_then(|p| p.country.as_ref())
        .map_or_else(|| tr.t("conn-place-unknown"), |c| country_name(tr, c));
    match place.and_then(|p| p.network.as_ref()) {
        Some(n) => format!("{country} · {}", network_text(tr, n)),
        None => country,
    }
}

/// The calm sentence that explains a program's tag.
pub(super) fn tag_note_text(tr: Tr, note: TagNote) -> String {
    tr.t(match note {
        TagNote::NotOnList => "conn-note-not-on-list",
        TagNote::UnusualFolder => "conn-note-unusual-folder",
        TagNote::NameOnly => "conn-note-name-only",
        TagNote::NameMatchOnly => "conn-note-name-match-only",
        TagNote::ImitatesSystem => "conn-note-imitates-system",
        TagNote::TemporaryFolder => "conn-note-temporary-folder",
        TagNote::WindowsSystem => "conn-note-windows-system",
    })
}

fn row_view(tr: Tr, row: ProgramRow, os: Os, advanced: Signal<bool>) -> impl IntoView {
    let locale = tr.locale.get_untracked();
    let name = row
        .name
        .clone()
        .unwrap_or_else(|| tr.t("conn-unidentified-name"));
    // Not on the list: its tag already says so.
    let description = row
        .known
        .as_ref()
        .map_or_else(String::new, |k| match locale {
            Locale::FrCa => k.description.fr.clone(),
            Locale::EnCa => k.description.en.clone(),
        });
    let counts = {
        let mut parts = Vec::new();
        if row.internet > 0 {
            parts.push(tr.t_counts("conn-row-internet", &[("count", u64::from(row.internet))]));
        }
        if row.local_network > 0 {
            parts.push(tr.t_counts("conn-row-local", &[("count", u64::from(row.local_network))]));
        }
        if row.listening.iter().any(|l| l.open_to_network) {
            parts.push(tr.t("conn-row-listening"));
        } else if !row.listening.is_empty() && parts.is_empty() {
            parts.push(tr.t("conn-row-listening-local"));
        }
        parts.join(" · ")
    };
    let note = row.note.map(|n| tag_note_text(tr, n));
    let known = row.known.clone();
    // Distinct places of this program's internet addresses (approximate).
    let places: Vec<String> = {
        let mut seen = Vec::new();
        for e in row.endpoints.iter().filter(|e| e.reach == Reach::Internet) {
            let text = place_text(tr, e.place.as_ref());
            if !seen.contains(&text) {
                seen.push(text);
            }
        }
        seen
    };
    let endpoints = row.endpoints.clone();
    let listening = row.listening.clone();
    let pids = row.pids.clone();
    let path = row.path.clone();
    let take_a_look = row.tag == Tag::TakeALook;
    view! {
           <li>
               <details
                class="conn-row"
                class:conn-row-check=take_a_look
                prop:open=move || advanced.get()
            >
                   <summary>
                       <span class="conn-name">
                           <strong>{name}</strong>
                           <span class="subtle">{description}</span>
                       </span>
                       {tag_view(tr, row.tag, os)}
                       <span class="conn-counts">{counts}</span>
                   </summary>
                   <div class="conn-details">
                       {note.map(|n| view! { <p class="conn-note">{n}</p> })}
                       {(!places.is_empty())
                           .then(|| {
                               view! {
                                   <ul class="plain-list conn-places">
                                       {places.into_iter().map(|p| view! { <li>{p}</li> }).collect_view()}
                                   </ul>
                               }
                           })}
                       {known
                           .map(|k| {
                               view! {
                                   <p class="subtle">
                                       {tr.t_strings("conn-publisher", &[("publisher", k.publisher)])}
                                   </p>
                                   <p class="subtle conn-source">
                                       {tr.t_strings("conn-source", &[("source", k.source)])}
                                   </p>
                                   {k
                                       .name_undocumented
                                       .then(|| {
                                           view! {
                                               <p class="subtle small">{tr.t("conn-name-undocumented")}</p>
                                           }
                                       })}
                               }
                           })}
                       <Show when=move || advanced.get()>
                           <dl class="conn-advanced">
                               <dt>{tr.t("conn-details-addresses")}</dt>
                               <dd>
                                   <ul class="plain-list mono">
                                       {endpoints
                                           .iter()
                                           .map(|e| {
                                               let reach = match e.reach {
                                                   Reach::Internet => tr.t("conn-reach-internet"),
                                                   _ => tr.t("conn-reach-local"),
                                               };
                                               let addr = match e.address {
                                                   std::net::IpAddr::V6(v6) => format!("[{v6}]:{}", e.port),
                                                   std::net::IpAddr::V4(v4) => format!("{v4}:{}", e.port),
                                               };
                                               let times = if e.count > 1 {
                                                   format!(" ×{}", e.count)
                                               } else {
                                                   String::new()
                                               };
                                               let place = if e.reach == Reach::Internet {
    format!(" · {}", place_text(tr, e.place.as_ref()))
    } else {
    String::new()
    };
                                               view! { <li>{addr}{times} " (" {reach} ")" {place}</li> }
                                           })
                                           .collect_view()}
                                   </ul>
                               </dd>
                               {(!listening.is_empty())
                                   .then(|| {
                                       let text = listening
                                           .iter()
                                           .map(|l| {
                                               format!(
                                                   "{} {}{}",
                                                   match l.protocol {
                                                       vestige_core::connections::Protocol::Tcp => "TCP",
                                                       vestige_core::connections::Protocol::Udp => "UDP",
                                                   },
                                                   l.port,
                                                   if l.open_to_network {
                                                       format!(" ({})", tr.t("conn-listen-open"))
                                                   } else {
                                                       String::new()
                                                   },
                                               )
                                           })
                                           .collect::<Vec<_>>()
                                           .join(", ");
                                       view! {
                                           <dt>{tr.t("conn-details-listening")}</dt>
                                           <dd class="mono">{text}</dd>
                                       }
                                   })}
                               <dt>{tr.t("conn-details-pids")}</dt>
                               <dd class="mono">
                                   {pids.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")}
                               </dd>
                               <dt>{tr.t("conn-details-folder")}</dt>
                               <dd class="mono">
                                   {path.clone().unwrap_or_else(|| tr.t("conn-details-folder-unknown"))}
                               </dd>
                           </dl>
                       </Show>
                   </div>
               </details>
           </li>
       }
}

fn bucket_list<T>(tr: Tr, buckets: Vec<Bucket<T>>, label: impl Fn(&T) -> String) -> impl IntoView {
    let items: Vec<(String, String)> = buckets
        .iter()
        .map(|b| {
            let name = b
                .key
                .as_ref()
                .map_or_else(|| tr.t("conn-where-unknown"), &label);
            let counts = tr.t_counts(
                "conn-where-row",
                &[
                    ("connections", u64::from(b.connections)),
                    ("addresses", u64::from(b.addresses)),
                ],
            );
            (name, counts)
        })
        .collect();
    view! {
        <ul class="where-list">
            {items
                .into_iter()
                .map(|(name, counts)| {
                    view! {
                        <li>
                            <span>{name}</span>
                            <span class="subtle">{counts}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

fn protection_keys(p: Protection) -> (&'static str, &'static str) {
    match p {
        Protection::Open => ("wifi-protection-open", "wifi-protection-open-help"),
        Protection::EnhancedOpen => (
            "wifi-protection-enhanced-open",
            "wifi-protection-enhanced-open-help",
        ),
        Protection::Wep => ("wifi-protection-wep", "wifi-protection-wep-help"),
        Protection::WpaPersonal | Protection::WpaEnterprise => {
            ("wifi-protection-wpa", "wifi-protection-wpa-help")
        }
        Protection::Wpa2Personal => (
            "wifi-protection-wpa2-personal",
            "wifi-protection-wpa2-personal-help",
        ),
        Protection::Wpa2Enterprise => (
            "wifi-protection-wpa2-enterprise",
            "wifi-protection-wpa2-enterprise-help",
        ),
        Protection::Wpa3Personal => (
            "wifi-protection-wpa3-personal",
            "wifi-protection-wpa3-personal-help",
        ),
        Protection::Wpa3Enterprise => (
            "wifi-protection-wpa3-enterprise",
            "wifi-protection-wpa3-enterprise-help",
        ),
        Protection::Other => ("wifi-protection-other", "wifi-protection-other-help"),
    }
}

fn encryption_key(e: Encryption) -> &'static str {
    match e {
        Encryption::None => "wifi-encryption-none",
        Encryption::Wep => "wifi-encryption-wep",
        Encryption::Tkip => "wifi-encryption-tkip",
        Encryption::Ccmp => "wifi-encryption-ccmp",
        Encryption::Gcmp => "wifi-encryption-gcmp",
        Encryption::Other => "wifi-encryption-other",
    }
}

fn wifi_view(tr: Tr, status: WifiStatus, os: Os, advanced: Signal<bool>) -> impl IntoView {
    if let (false, Some(key)) = (advanced.get_untracked(), simple_wifi_key(status)) {
        return view! {
            <section class="card" aria-labelledby="wifi-title">
                <h2 id="wifi-title">{tr.t("wifi-title")}</h2>
                <p class="simple-line">{tr.t(key)}</p>
                <p class="subtle">{tr.t("wifi-no-name")}</p>
            </section>
        }
        .into_any();
    }
    let body = match status {
        WifiStatus::NotWifi => view! { <p>{tr.t("wifi-not-wifi")}</p> }.into_any(),
        WifiStatus::Unavailable => view! { <p>{tr.t("wifi-unavailable")}</p> }.into_any(),
        WifiStatus::Connected {
            protection,
            encryption,
            bars,
            internet_elsewhere,
        } => {
            let (protection_text, help) = match protection {
                Some(p) => {
                    let (label, help) = protection_keys(p);
                    (tr.t(label), Some(tr.t(help)))
                }
                None if os == Os::Linux => (tr.t("wifi-protection-linux"), None),
                None => (tr.t("wifi-not-reported"), None),
            };
            let encryption_text =
                encryption.map_or_else(|| tr.t("wifi-not-reported"), |e| tr.t(encryption_key(e)));
            let bars_text = bars.map_or_else(
                || tr.t("wifi-not-reported"),
                |b| tr.t_counts("wifi-bars", &[("bars", u64::from(b))]),
            );
            view! {
                {internet_elsewhere.then(|| view! { <p>{tr.t("wifi-internet-elsewhere")}</p> })}
                <dl class="conn-advanced wifi-facts">
                    <dt>{tr.t("wifi-protection")}</dt>
                    <dd>
                        {protection_text}
                        {help.map(|h| view! { <span class="subtle wifi-help">{h}</span> })}
                    </dd>
                    <AdvancedOnly>
                        <dt>{tr.t("wifi-encryption")}</dt>
                        <dd>{encryption_text.clone()}</dd>
                    </AdvancedOnly>
                    <dt>{tr.t("wifi-signal")}</dt>
                    <dd>{bars_text}</dd>
                </dl>
            }
            .into_any()
        }
    };
    view! {
        <section class="card" aria-labelledby="wifi-title">
            <h2 id="wifi-title">{tr.t("wifi-title")}</h2>
            {body}
            <p class="subtle">{tr.t("wifi-no-name")}</p>
        </section>
    }
    .into_any()
}

/// Proof that the person asked Vestige to look at this computer (owner's rule, 2026-11-21:
/// My computer reads nothing until asked). [`read_now`] needs one, and there are only three ways
/// to get one: a click on "Look at my computer" or "Refresh", the saved "Remember my choice"
/// setting, or the Advanced auto-refresh that the person turned on. A guard test
/// (`xtask/tests/workspace_guard.rs`) checks that the reads happen only in [`read_now`] and that
/// this proof is made only here.
pub(crate) struct UserAsked(());

impl UserAsked {
    /// A click on "Look at my computer" or "Refresh".
    fn clicked(_click: &leptos::ev::MouseEvent) -> Self {
        Self(())
    }

    /// "Remember my choice" is on: the page may look as soon as it opens.
    fn remembered(status: Option<&vestige_ipc::AppStatus>) -> Option<Self> {
        status
            .is_some_and(|s| s.computer_read_on_open)
            .then_some(Self(()))
    }

    /// The Advanced auto-refresh, only while the person has it turned on.
    fn auto_refresh(turned_on: bool) -> Option<Self> {
        turned_on.then_some(Self(()))
    }
}

/// How often the Advanced auto-refresh looks again (only while it is turned on).
const AUTO_REFRESH: std::time::Duration = std::time::Duration::from_secs(30);

/// The page's sections (`docs/design/ui-v3.md`, `docs/design/traffic.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Connections,
    Wifi,
    Traffic,
    Firewall,
}

/// What one look reads. Simple has one button for everything; in Advanced each section's
/// button reads only what that section shows (owner, 2026-11-22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Everything,
    Connections,
    Wifi,
}

impl Look {
    fn for_view(advanced: bool, section: Section) -> Self {
        match (advanced, section) {
            (false, _) => Self::Everything,
            (true, Section::Connections) => Self::Connections,
            (true, Section::Wifi) => Self::Wifi,
            // Traffic and Firewall read only through their own buttons (never through a look).
            (true, Section::Traffic | Section::Firewall) => Self::Connections,
        }
    }
}

/// Reads this computer once: the connection table, the Wi-Fi state, or both. The only place
/// that does.
fn read_now(
    _asked: UserAsked,
    what: Look,
    loading: RwSignal<bool>,
    report: RwSignal<Option<Result<ConnectionsReport, ()>>>,
    wifi: RwSignal<Option<WifiStatus>>,
    wifi_loading: RwSignal<bool>,
) {
    if what != Look::Wifi {
        loading.set(true);
        spawn_local(async move {
            let result = ipc::connections_snapshot().await.map_err(|_| ());
            // `try_set`: after the page is left, the answer is dropped.
            report.try_set(Some(result));
            loading.try_set(false);
        });
    }
    if what != Look::Connections {
        wifi_loading.set(true);
        spawn_local(async move {
            let status = ipc::wifi_status().await.unwrap_or(WifiStatus::Unavailable);
            wifi.try_set(Some(status));
            wifi_loading.try_set(false);
        });
    }
}

#[component]
pub(crate) fn ConnectionsPage() -> impl IntoView {
    let tr = use_tr();
    let StatusCtx(status) = expect_context::<StatusCtx>();
    let errors = Errors::get();
    let report = RwSignal::new(None::<Result<ConnectionsReport, ()>>);
    // The global Simple/Advanced switch: Advanced opens every program row and shows addresses,
    // ports, folders and per-address details; Simple closes them.
    let advanced = crate::display::use_advanced();
    let loading = RwSignal::new(false);
    let wifi = RwSignal::new(None::<WifiStatus>);
    let wifi_loading = RwSignal::new(false);
    // The dashboard (Traffic) first: it reads nothing until "Start watching".
    let section = RwSignal::new(Section::Traffic);
    // Traffic: watching goes on across the tabs and stops when the page is left.
    let traffic = super::traffic::TrafficState::new();
    let target = move || Look::for_view(advanced.get_untracked(), section.get_untracked());
    // Advanced filters: local only, kept when the language changes, reset when leaving.
    let search = RwSignal::new(String::new());
    let tag_filter = RwSignal::new(TagFilter::All);
    let reach_filter = RwSignal::new(ReachFilter::All);
    // Advanced auto-refresh: off by default, page state only (never saved).
    let auto = RwSignal::new(false);
    let timer = StoredValue::new_local(None::<IntervalHandle>);
    let remember = move || status.with(|s| s.as_ref().is_some_and(|s| s.computer_read_on_open));

    // Nothing is read when the page opens, unless "Remember my choice" is on.
    if let Some(asked) = UserAsked::remembered(status.get_untracked().as_ref()) {
        read_now(asked, Look::Everything, loading, report, wifi, wifi_loading);
    }
    let look = move |click: leptos::ev::MouseEvent| {
        read_now(
            UserAsked::clicked(&click),
            target(),
            loading,
            report,
            wifi,
            wifi_loading,
        );
    };
    let save_remember = move |on: bool| {
        spawn_local(async move {
            match ipc::set_computer_read_on_open(on).await {
                Ok(updated) => status.set(Some(updated)),
                Err(_) => {
                    errors.save_failed();
                    status.update(|_| ());
                }
            }
        });
    };
    // The auto-refresh timer exists only while it is turned on (Advanced), and stops when the
    // view goes back to Simple or the page is left.
    Effect::new(move |_| {
        let on = auto.get() && advanced.get();
        if let Some(handle) = timer.try_get_value().flatten() {
            handle.clear();
        }
        let handle = on
            .then(|| {
                set_interval_with_handle(
                    move || {
                        let still_on = auto.get_untracked() && advanced.get_untracked();
                        if let Some(asked) = UserAsked::auto_refresh(still_on) {
                            read_now(asked, target(), loading, report, wifi, wifi_loading);
                        }
                    },
                    AUTO_REFRESH,
                )
                .ok()
            })
            .flatten();
        timer.try_set_value(handle);
    });
    // The snapshot is page state only: dropped with the page, and no more reading.
    on_cleanup(move || {
        if let Some(handle) = timer.try_get_value().flatten() {
            handle.clear();
        }
        report.try_set(None);
        wifi.try_set(None);
    });
    let looked = move || report.with(Option::is_some) || loading.get();
    let wifi_looked = move || wifi.with(Option::is_some) || wifi_loading.get();
    // The Wi-Fi texts that differ on Linux (the platform comes from the keychain the app uses).
    let os = move || match status.with(|s| s.as_ref().map(|s| s.keychain)) {
        Some(vestige_ipc::Keychain::SecretService) => Os::Linux,
        _ => Os::Windows,
    };
    // "What this page looks at", with the section's button (Simple: one button for all).
    let ask_card = move |button: &'static str| {
        view! {
            <section class="card" aria-labelledby="conn-ask-title">
                <h2 id="conn-ask-title">{move || tr.t("conn-ask-title")}</h2>
                <p>{move || tr.t("conn-ask-body")}</p>
                <div class="actions">
                    <button type="button" class="btn btn-primary btn-main" on:click=look>
                        {move || tr.t(if advanced.get() { button } else { "conn-ask-button" })}
                    </button>
                </div>
                <label class="checkbox">
                    <input
                        type="checkbox"
                        prop:checked=remember
                        on:change=move |ev| save_remember(event_target_checked(&ev))
                    />
                    <span>{move || tr.t("conn-remember")}</span>
                </label>
                <p class="subtle">{move || tr.t("conn-remember-help")}</p>
            </section>
        }
    };
    // Refresh reads again only on a click: the section's part in Advanced, everything in Simple.
    let refresh = move |busy: Signal<bool>| {
        view! {
            <div class="page-action">
                <button
                    type="button"
                    class="btn btn-outline"
                    disabled=move || busy.get()
                    aria-describedby="conn-refresh-why"
                    on:click=look
                >
                    {icon(Icon::Refresh)}
                    <span>{move || tr.t("conn-refresh")}</span>
                </button>
                <span id="conn-refresh-why" class="reason">
                    {move || busy.get().then(|| tr.t("loading"))}
                </span>
            </div>
        }
    };

    view! {
        <PageFrame title="simple-nav-computer" purpose="page-purpose-computer">
            <SectionTabs
                current=section
                tabs=vec![
                    (Section::Traffic, "conn-tab-traffic"),
                    (Section::Connections, "conn-tab-connections"),
                    (Section::Wifi, "conn-tab-wifi"),
                    (Section::Firewall, "conn-tab-firewall"),
                ]
                label="page-sections"
            />
            <Show when=move || section.get() == Section::Connections>
                <Show when=looked fallback=move || ask_card("conn-ask-connections")>
                    {refresh(Signal::derive(move || loading.get()))}
                    <AdvancedOnly>
                        <p class="subtle">{move || tr.t("conn-intro")}</p>
                        <label class="checkbox">
                            <input
                                type="checkbox"
                                prop:checked=move || auto.get()
                                on:change=move |ev| auto.set(event_target_checked(&ev))
                            />
                            <span>{move || tr.t("conn-auto-refresh")}</span>
                        </label>
                    </AdvancedOnly>
                </Show>
                {move || match report.get() {
                    None if loading.get() => view! {
                        <p class="loading-line" role="status">
                            <span class="spinner" aria-hidden="true"></span>
                            {tr.t("loading")}
                        </p>
                    }
                    .into_any(),
                    None => ().into_any(),
                    Some(Err(())) => {
                        view! {
                            <p class="banner banner-danger" role="alert">
                                {icon(Icon::Warning)} <span>{tr.t("conn-error")}</span>
                            </p>
                        }
                            .into_any()
                    }
                    Some(Ok(r)) => report_view(tr, r, advanced, search, tag_filter, reach_filter),
                }}
            </Show>
            <Show when=move || section.get() == Section::Wifi>
                <Show when=wifi_looked fallback=move || ask_card("conn-ask-wifi")>
                    {refresh(Signal::derive(move || wifi_loading.get()))}
                </Show>
                {move || match wifi.get() {
                    None if wifi_loading.get() => view! {
                        <p class="loading-line" role="status">
                            <span class="spinner" aria-hidden="true"></span>
                            {tr.t("loading")}
                        </p>
                    }
                    .into_any(),
                    None => ().into_any(),
                    Some(w) => {
                        let demo = use_context::<StatusCtx>()
                            .is_some_and(|StatusCtx(st)| st.with(|st| st.as_ref().is_some_and(|st| st.demo)));
                        view! {
                            {demo.then(|| view! {
                                <p class="banner banner-warning" role="note">
                                    {icon(Icon::Sparkles)} <span>{tr.t("wifi-demo")}</span>
                                </p>
                            })}
                            {wifi_view(tr, w, os(), advanced)}
                        }
                        .into_any()
                    }
                }}
            </Show>
            <Show when=move || section.get() == Section::Traffic>
                <super::traffic::TrafficSection
                    state=traffic
                    os=Signal::derive(os)
                    advanced=advanced
                />
            </Show>
            <Show when=move || section.get() == Section::Firewall>
                <super::firewall::FirewallSection />
            </Show>
        </PageFrame>
    }
}

/// Simple: "Most connections go to: Canada, United States." (the two largest countries).
fn top_countries(tr: Tr, r: &ConnectionsReport) -> String {
    let names: Vec<String> = r
        .destinations
        .by_country
        .iter()
        .filter_map(|b| b.key.as_ref())
        .take(2)
        .map(|c| country_name(tr, c))
        .collect();
    if names.is_empty() {
        tr.t("simple-where-none")
    } else {
        tr.t_strings(
            "simple-where-top",
            &[("countries", tr.with(|i| i.list(&names)))],
        )
    }
}

fn report_view(
    tr: Tr,
    r: ConnectionsReport,
    advanced: Signal<bool>,
    search: RwSignal<String>,
    tag_filter: RwSignal<TagFilter>,
    reach_filter: RwSignal<ReachFilter>,
) -> AnyView {
    let os = r.os;
    let overview = r.overview;
    let (status_line, brief, notes, destinations) = tr.with(|i18n| {
        (
            i18n.explain(Subject::ConnectionsStatus(&overview)),
            i18n.explain(Subject::ConnectionsBrief(&overview)),
            i18n.explain_lines(Subject::ConnectionsNotes(&overview)),
            i18n.explain(Subject::Destinations(&r.destinations)),
        )
    });
    let taken = tr.t_strings(
        "conn-taken-at",
        &[("time", date_time(r.taken_at, tr.locale.get()))],
    );
    let top = top_countries(tr, &r);
    // Programs with something to show: a connection, or a port open to the network.
    let rows: Vec<ProgramRow> = r
        .rows
        .iter()
        .filter(|row| {
            row.internet + row.local_network > 0 || row.listening.iter().any(|l| l.open_to_network)
        })
        .cloned()
        .collect();
    let empty = rows.is_empty();
    let rows = StoredValue::new(rows);
    let has_places = r.destinations.addresses > 0;
    let by_country = r.destinations.by_country.clone();
    let by_network = r.destinations.by_network.clone();

    view! {
        {r
            .demo
            .then(|| {
                view! {
                    <p class="banner banner-warning" role="note">
                        {icon(Icon::Sparkles)} <span>{tr.t("conn-demo")}</span>
                    </p>
                }
            })}
        <section class="card" aria-labelledby="conn-normal-title">
            <h2 id="conn-normal-title">{tr.t("conn-normal-title")}</h2>
            // Both views: the status, the counts, then the calm explanations as short lines,
            // folded under "Why?" (open by default in Advanced).
            <p class="simple-headline" aria-live="polite">{status_line.clone()}</p>
            <p>{brief.clone()}</p>
            {(!notes.is_empty())
                .then(|| {
                    view! {
                        <details class="conn-why" open=advanced.get_untracked()>
                            <summary>{tr.t("conn-normal-why")}</summary>
                            <div class="explain-lines">
                                {notes.iter().map(|line| view! { <p>{line.clone()}</p> }).collect_view()}
                            </div>
                        </details>
                    }
                })}
            <p class="subtle">{taken}</p>
            <p class="subtle">{tr.t("conn-limits")}</p>
        </section>
        <section class="card" aria-labelledby="conn-where-title">
            <h2 id="conn-where-title">{tr.t("conn-where-title")}</h2>
            <SimpleOnly>
                <p>{top.clone()}</p>
            </SimpleOnly>
            <AdvancedOnly>
                <p>{destinations.clone()}</p>
                {has_places
                    .then(|| {
                        view! {
                            <div class="where-grid">
                                <div>
                                    <h3>{tr.t("conn-where-countries")}</h3>
                                    {bucket_list(tr, by_country.clone(), move |c| country_name(tr, c))}
                                </div>
                                <div>
                                    <h3>{tr.t("conn-where-networks")}</h3>
                                    {bucket_list(tr, by_network.clone(), move |n| network_text(tr, n))}
                                </div>
                            </div>
                        }
                    })}
            </AdvancedOnly>
            <p class="conn-approximate">
                {icon(Icon::Info)} <span>{tr.t("conn-approximate")}</span>
            </p>
            <p class="subtle">{tr.t("conn-attribution")}</p>
        </section>
        <section class="card" aria-labelledby="conn-programs-title">
            <h2 id="conn-programs-title">{tr.t("conn-programs-title")}</h2>
            {if empty {
                view! { <p class="muted">{tr.t("conn-empty")}</p> }.into_any()
            } else {
                view! {
                    <SimpleOnly>{simple_programs(tr, rows, os, advanced)}</SimpleOnly>
                    <AdvancedOnly>
                        {advanced_programs(tr, rows, os, advanced, search, tag_filter, reach_filter)}
                    </AdvancedOnly>
                }
                    .into_any()
            }}
            {(overview.recently_closed > 0)
                .then(|| {
                    view! {
                        <p class="subtle">
                            {tr.t_counts(
                                "conn-recently-closed",
                                &[("count", u64::from(overview.recently_closed))],
                            )}
                        </p>
                    }
                })}
        </section>
        <AdvancedOnly>
            <section class="card" aria-labelledby="conn-what-title">
                <h2 id="conn-what-title">{tr.t("conn-what-title")}</h2>
                <p>{tr.t("conn-what-body")}</p>
            </section>
        </AdvancedOnly>
    }
        .into_any()
}

/// Simple: the programs worth a look first (open in a list), the others folded under
/// "Other programs (N)".
fn simple_programs(
    tr: Tr,
    rows: StoredValue<Vec<ProgramRow>>,
    os: Os,
    advanced: Signal<bool>,
) -> impl IntoView {
    let (look, others): (Vec<ProgramRow>, Vec<ProgramRow>) = rows
        .get_value()
        .into_iter()
        .partition(|row| row.tag == Tag::TakeALook);
    let count = others.len() as u64;
    view! {
        {(!look.is_empty())
            .then(|| {
                view! {
                    <ul class="conn-list">
                        {look.into_iter().map(|row| row_view(tr, row, os, advanced)).collect_view()}
                    </ul>
                }
            })}
        {(count > 0)
            .then(|| {
                view! {
                    <details class="simple-fold">
                        <summary>{tr.t_counts("simple-other-programs", &[("count", count)])}</summary>
                        <ul class="conn-list">
                            {others
                                .into_iter()
                                .map(|row| row_view(tr, row, os, advanced))
                                .collect_view()}
                        </ul>
                    </details>
                }
            })}
    }
}

/// Advanced: every program, with a search by name and filters by tag and by reach.
fn advanced_programs(
    tr: Tr,
    rows: StoredValue<Vec<ProgramRow>>,
    os: Os,
    advanced: Signal<bool>,
    search: RwSignal<String>,
    tag_filter: RwSignal<TagFilter>,
    reach_filter: RwSignal<ReachFilter>,
) -> impl IntoView {
    view! {
        <div class="list-tools">
            <label class="visually-hidden" for="conn-search">{move || tr.t("conn-search")}</label>
            <input
                id="conn-search"
                class="input"
                type="search"
                autocomplete="off"
                spellcheck="false"
                placeholder=move || tr.t("conn-search")
                prop:value=move || search.get()
                on:input=move |ev| search.set(event_target_value(&ev))
            />
            {pills(tr, "conn-filter-tag", &TagFilter::ALL, TagFilter::message_id, tag_filter)}
            {pills(tr, "conn-filter-reach", &ReachFilter::ALL, ReachFilter::message_id, reach_filter)}
        </div>
        {move || {
            let needle = search.get().trim().to_lowercase();
            let (tag, reach) = (tag_filter.get(), reach_filter.get());
            let shown: Vec<ProgramRow> = rows.with_value(|all| {
                all.iter()
                    .filter(|row| tag.matches(row.tag) && reach.matches(row))
                    .filter(|row| {
                        needle.is_empty()
                            || row.name.as_deref().is_some_and(|n| n.to_lowercase().contains(&needle))
                    })
                    .cloned()
                    .collect()
            });
            if shown.is_empty() {
                view! { <p class="muted">{tr.t("filter-no-match")}</p> }.into_any()
            } else {
                view! {
                    <ul class="conn-list">
                        {shown.into_iter().map(|row| row_view(tr, row, os, advanced)).collect_view()}
                    </ul>
                }
                    .into_any()
            }
        }}
    }
}
