//! My connections page: a live snapshot of which programs are connected to other computers,
//! the "Is this normal?" summary (through the `Explainer`), and one row per program.
//!
//! The snapshot lives only in this page's state: it is dropped when the user leaves the page.
//! Addresses, ports, process numbers and folders show only with "Advanced".

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::connections::{ConnectionsReport, Os, ProgramRow, Reach, Tag, TagNote};
use vestige_core::explain::{Explainer as _, Subject};
use vestige_i18n::Locale;

use super::dashboard::format::date_time;
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

fn tag_view(tr: Tr, tag: Tag, os: Os) -> impl IntoView {
    let (key, class) = match tag {
        Tag::TakeALook => ("conn-tag-take-a-look", "badge badge-medium"),
        Tag::Unidentified => ("conn-tag-unidentified", "badge"),
        Tag::System => (
            match os {
                Os::Windows => "conn-tag-system-windows",
                Os::Linux => "conn-tag-system-linux",
            },
            "badge",
        ),
        Tag::Known => ("conn-tag-known", "badge badge-low"),
    };
    view! { <span class=class>{tr.t(key)}</span> }
}

fn row_view(tr: Tr, row: ProgramRow, os: Os, advanced: RwSignal<bool>) -> impl IntoView {
    let locale = tr.locale.get_untracked();
    let name = row
        .name
        .clone()
        .unwrap_or_else(|| tr.t("conn-unidentified-name"));
    let description = row.known.as_ref().map_or_else(
        || {
            if row.tag == Tag::Unidentified {
                String::new()
            } else {
                tr.t("conn-not-on-list-description")
            }
        },
        |k| match locale {
            Locale::FrCa => k.description.fr.clone(),
            Locale::EnCa => k.description.en.clone(),
        },
    );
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
    let note = row.note.map(|n| match n {
        TagNote::NotOnList => tr.t("conn-note-not-on-list"),
        TagNote::UnusualFolder => tr.t("conn-note-unusual-folder"),
        TagNote::NameOnly => tr.t("conn-note-name-only"),
        TagNote::WindowsSystem => tr.t("conn-note-windows-system"),
    });
    let known = row.known.clone();
    let endpoints = row.endpoints.clone();
    let listening = row.listening.clone();
    let pids = row.pids.clone();
    let path = row.path.clone();
    let take_a_look = row.tag == Tag::TakeALook;
    view! {
        <li>
            <details class="conn-row" class:conn-row-check=take_a_look>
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
                    {known
                        .map(|k| {
                            view! {
                                <p class="subtle">
                                    {tr.t_strings("conn-publisher", &[("publisher", k.publisher)])}
                                </p>
                                <p class="subtle conn-source">
                                    {tr.t_strings("conn-source", &[("source", k.source)])}
                                </p>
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
                                            view! { <li>{addr}{times} " (" {reach} ")"</li> }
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

#[component]
pub(crate) fn ConnectionsPage() -> impl IntoView {
    let tr = use_tr();
    let report = RwSignal::new(None::<Result<ConnectionsReport, ()>>);
    let advanced = RwSignal::new(false);
    let loading = RwSignal::new(false);

    let refresh = move || {
        loading.set(true);
        spawn_local(async move {
            let result = ipc::connections_snapshot().await.map_err(|_| ());
            report.try_set(Some(result));
            loading.try_set(false);
        });
    };
    refresh();
    // The snapshot is page state only: dropped with the page.
    on_cleanup(move || {
        report.try_set(None);
    });

    view! {
        <div class="page-head">
            <h1>{move || tr.t("nav-connections")}</h1>
            <div class="btn-row">
                <button
                    type="button"
                    class="seg-btn conn-advanced-toggle"
                    class:active=move || advanced.get()
                    aria-pressed=move || advanced.get().to_string()
                    on:click=move |_| advanced.update(|a| *a = !*a)
                >
                    {move || tr.t("conn-advanced")}
                </button>
                <button
                    type="button"
                    class="btn btn-outline"
                    disabled=move || loading.get()
                    on:click=move |_| refresh()
                >
                    {icon(Icon::Refresh)}
                    <span>{move || tr.t("conn-refresh")}</span>
                </button>
            </div>
        </div>
        <div class="stack">
            <p class="subtle">{move || tr.t("conn-intro")}</p>
            {move || match report.get() {
                None => view! { <p class="muted">{tr.t("loading")}</p> }.into_any(),
                Some(Err(())) => {
                    view! {
                        <p class="banner banner-danger" role="alert">
                            {icon(Icon::Warning)} <span>{tr.t("conn-error")}</span>
                        </p>
                    }
                        .into_any()
                }
                Some(Ok(r)) => {
                    let os = r.os;
                    let overview = r.overview;
                    let summary = tr.with(|i18n| i18n.explain(Subject::Connections(&overview)));
                    let taken = tr
                        .t_strings(
                            "conn-taken-at",
                            &[("time", date_time(r.taken_at, tr.locale.get()))],
                        );
                    let empty = r.rows.iter().all(|row| row.internet + row.local_network == 0)
                        && r.rows.iter().all(|row| !row.listening.iter().any(|l| l.open_to_network));
                    let rows = r.rows.clone();
                    view! {
                        {r
                            .demo
                            .then(|| {
                                view! {
                                    <p class="banner banner-info" role="note">
                                        {icon(Icon::Info)} <span>{tr.t("conn-demo")}</span>
                                    </p>
                                }
                            })}
                        <section class="card" aria-labelledby="conn-normal-title">
                            <h2 id="conn-normal-title">{tr.t("conn-normal-title")}</h2>
                            <p aria-live="polite">{summary}</p>
                            <p class="subtle">{taken}</p>
                            <p class="subtle">{tr.t("conn-limits")}</p>
                        </section>
                        <section class="card" aria-labelledby="conn-programs-title">
                            <h2 id="conn-programs-title">{tr.t("conn-programs-title")}</h2>
                            {if empty {
                                view! { <p class="muted">{tr.t("conn-empty")}</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="conn-list">
                                        {rows
                                            .into_iter()
                                            .filter(|row| {
                                                row.internet + row.local_network > 0
                                                    || row.listening.iter().any(|l| l.open_to_network)
                                            })
                                            .map(|row| row_view(tr, row, os, advanced))
                                            .collect_view()}
                                    </ul>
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
                        <section class="card" aria-labelledby="conn-what-title">
                            <h2 id="conn-what-title">{tr.t("conn-what-title")}</h2>
                            <p>{tr.t("conn-what-body")}</p>
                        </section>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
