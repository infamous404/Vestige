//! Network ledger page: every request Vestige itself sent this session (host, time, purpose,
//! kind of data sent, sizes), and the complete list of hosts it is able to contact.
//!
//! No personal data is shown or even held here: the backend's ledger keeps none. Requests made
//! by the window's web engine (WebView2) are outside Vestige's reach and are not listed; the
//! page says so.

use std::collections::BTreeMap;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::ledger::{LedgerEntry, Purpose};
use vestige_i18n::Locale;
use vestige_ipc::LedgerView;

use super::dashboard::format::date_time;
use crate::app::Errors;
use crate::components::PageFrame;
use crate::display::{AdvancedOnly, SimpleOnly};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

/// Rows shown before "Show all".
const FIRST_ROWS: usize = 25;

/// "512 B" / "1.4 kB" (fr-CA: "512 o" / "1,4 ko").
fn size(tr: Tr, bytes: u64) -> String {
    if bytes < 1000 {
        return tr.t_strings("ledger-size-bytes", &[("n", bytes.to_string())]);
    }
    let tenths = (bytes + 50) / 100;
    let separator = match tr.locale.get() {
        Locale::FrCa => ",",
        Locale::EnCa => ".",
    };
    let whole = tr.with(|i18n| i18n.number(tenths / 10));
    tr.t_strings(
        "ledger-size-kb",
        &[("n", format!("{whole}{separator}{}", tenths % 10))],
    )
}

/// Requests to one host for one purpose, added up.
#[derive(Clone, PartialEq, Eq)]
struct Row {
    host: String,
    purpose: Purpose,
    requests: u64,
    /// Requests that got no answer (network error, timeout).
    unanswered: u64,
    sent: u64,
    received: u64,
    last: u64,
}

fn rows(entries: &[LedgerEntry]) -> Vec<Row> {
    let mut by_host: BTreeMap<(Purpose, &str), Row> = BTreeMap::new();
    for e in entries {
        let row = by_host
            .entry((e.purpose, e.host.as_str()))
            .or_insert_with(|| Row {
                host: e.host.clone(),
                purpose: e.purpose,
                requests: 0,
                unanswered: 0,
                sent: 0,
                received: 0,
                last: 0,
            });
        row.requests += 1;
        row.unanswered += u64::from(e.status.is_none());
        row.sent += u64::from(e.bytes_sent);
        row.received += u64::from(e.bytes_received);
        row.last = row.last.max(e.at);
    }
    let mut rows: Vec<Row> = by_host.into_values().collect();
    // Latest first; lookups before the long list of websites when times are equal.
    rows.sort_by(|a, b| {
        b.last
            .cmp(&a.last)
            .then(a.purpose.cmp(&b.purpose))
            .then(a.host.cmp(&b.host))
    });
    rows
}

/// Totals per purpose, in a fixed order.
fn totals(entries: &[LedgerEntry]) -> Vec<(Purpose, u64, u64, u64)> {
    Purpose::ALL
        .into_iter()
        .map(|purpose| {
            let mine = entries.iter().filter(|e| e.purpose == purpose);
            let (mut n, mut sent, mut received) = (0, 0, 0);
            for e in mine {
                n += 1;
                sent += u64::from(e.bytes_sent);
                received += u64::from(e.bytes_received);
            }
            (purpose, n, sent, received)
        })
        .collect()
}

fn requests_table(tr: Tr, entries: &[LedgerEntry], show_all: RwSignal<bool>) -> impl IntoView {
    let all = rows(entries);
    let total = all.len();
    let locale = tr.locale.get();
    let shown: Vec<Row> = if show_all.get() {
        all
    } else {
        all.into_iter().take(FIRST_ROWS).collect()
    };
    view! {
        <div class="table-wrap">
            <table class="ledger-table">
                <caption class="visually-hidden">{tr.t("ledger-requests-title")}</caption>
                <thead>
                    <tr>
                        <th scope="col">{tr.t("ledger-col-host")}</th>
                        <th scope="col">{tr.t("ledger-col-purpose")}</th>
                        <th scope="col">{tr.t("ledger-col-data")}</th>
                        <th scope="col" class="num">{tr.t("ledger-col-requests")}</th>
                        <AdvancedOnly>
                            <th scope="col" class="num">{tr.t("ledger-col-sent")}</th>
                            <th scope="col" class="num">{tr.t("ledger-col-received")}</th>
                        </AdvancedOnly>
                        <th scope="col">{tr.t("ledger-col-last")}</th>
                    </tr>
                </thead>
                <tbody>
                    {shown
                        .into_iter()
                        .map(|row| {
                            let unanswered = (row.unanswered > 0)
                                .then(|| {
                                    tr.t_counts(
                                        "ledger-unanswered",
                                        &[("count", row.unanswered)],
                                    )
                                });
                            view! {
                                <tr>
                                    <th scope="row" class="host" translate="no">{row.host}</th>
                                    <td>{tr.t(row.purpose.message_id())}</td>
                                    <td>{tr.t(row.purpose.data_sent().message_id())}</td>
                                    <td class="num">
                                        {tr.with(|i18n| i18n.number(row.requests))}
                                        {unanswered
                                            .map(|text| {
                                                view! { <span class="subtle small">" · " {text}</span> }
                                            })}
                                    </td>
                                    <AdvancedOnly>
                                        <td class="num">{size(tr, row.sent)}</td>
                                        <td class="num">{size(tr, row.received)}</td>
                                    </AdvancedOnly>
                                    <td>{date_time(row.last, locale)}</td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
        {(total > FIRST_ROWS && !show_all.get())
            .then(|| {
                view! {
                    <div class="btn-row">
                        <button
                            type="button"
                            class="btn btn-outline btn-sm"
                            on:click=move |_| show_all.set(true)
                        >
                            {tr.t_counts("ledger-show-all", &[("count", total as u64)])}
                        </button>
                    </div>
                }
            })}
    }
}

fn host_list(hosts: Vec<String>) -> impl IntoView {
    view! {
        <ul class="host-list" translate="no">
            {hosts.into_iter().map(|host| view! { <li>{host}</li> }).collect_view()}
        </ul>
    }
}

#[component]
pub(crate) fn LedgerPage() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let view_data = RwSignal::new(None::<LedgerView>);
    let show_all = RwSignal::new(false);
    // Advanced filters: local only, reset when leaving the page.
    let purpose_filter = RwSignal::new(None::<Purpose>);
    let host_search = RwSignal::new(String::new());

    let load = move || {
        spawn_local(async move {
            if let Some(v) = errors.loaded(ipc::get_ledger().await) {
                view_data.set(Some(v));
            }
        });
    };
    load();
    let clear = move |_| {
        spawn_local(async move {
            match ipc::clear_ledger().await {
                Ok(v) => {
                    show_all.set(false);
                    view_data.set(Some(v));
                }
                Err(_) => errors.save_failed(),
            }
        });
    };

    view! {
        <PageFrame title="simple-nav-ledger" purpose="page-purpose-ledger">
            <div class="page-action">
                <button type="button" class="btn btn-outline" on:click=move |_| load()>
                    {icon(Icon::Refresh)}
                    <span>{move || tr.t("ledger-refresh")}</span>
                </button>
            </div>
            <section class="card" aria-labelledby="ledger-intro-title">
                <h2 id="ledger-intro-title">{move || tr.t("ledger-intro-title")}</h2>
                // The count, once something was sent ("nothing sent yet" is said once, below).
                <SimpleOnly>
                    {move || {
                        let count = view_data.with(|v| v.as_ref().map_or(0, |v| v.entries.len()));
                        (count > 0)
                            .then(|| {
                                view! {
                                    <p class="simple-line">
                                        {tr.t_counts("simple-trust-requests", &[("count", count as u64)])}
                                    </p>
                                }
                            })
                    }}
                </SimpleOnly>
                <AdvancedOnly>
                    <p>{move || tr.t("ledger-intro")}</p>
                </AdvancedOnly>
                <p class="subtle">{move || tr.t("ledger-session-only")}</p>
                <p class="banner banner-info" role="note">
                    {icon(Icon::Info)} <span>{move || tr.t("ledger-webview-note")}</span>
                </p>
            </section>

            {move || {
                let Some(v) = view_data.get() else {
                    return view! { <p class="muted">{tr.t("loading")}</p> }.into_any();
                };
                let entries = v.entries.clone();
                let empty = entries.is_empty();
                let dropped = v.dropped;
                let per_purpose = totals(&entries);
                let lookup_hosts = v.lookup_hosts.clone();
                let username_hosts = v.username_hosts.clone();
                let patterns = v.username_host_patterns.clone();
                let host_sites_on = v.host_sites_on;
                let site_count = username_hosts.len() as u64;
                let pattern_count = patterns.len() as u64;
                view! {
                    <section class="card" aria-labelledby="ledger-requests-title">
                        <h2 id="ledger-requests-title">{tr.t("ledger-requests-title")}</h2>
                        {if empty {
                            view! { <p class="empty-note">{tr.t("ledger-empty")}</p> }.into_any()
                        } else {
                            view! {
                                <ul class="ledger-totals">
                                    {per_purpose
                                        .into_iter()
                                        .filter(|(_, n, _, _)| *n > 0)
                                        .map(|(purpose, n, sent, received)| {
                                            view! {
                                                <li>
                                                    <strong>{tr.t(purpose.message_id())}</strong>
                                                    <SimpleOnly>
                                                        <span>{tr.t_counts("simple-requests-count", &[("count", n)])}</span>
                                                    </SimpleOnly>
                                                    <AdvancedOnly>
                                                    <span>
                                                        {tr
                                                            .t_strings(
                                                                "ledger-total-line",
                                                                &[
                                                                    ("requests", tr.t_counts("ledger-requests-count", &[("count", n)])),
                                                                    ("data", tr.t(purpose.data_sent().message_id())),
                                                                    ("sent", size(tr, sent)),
                                                                    ("received", size(tr, received)),
                                                                ],
                                                            )}
                                                    </span>
                                                    </AdvancedOnly>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                                {(dropped > 0)
                                    .then(|| {
                                        view! {
                                            <p class="note small">
                                                {icon(Icon::Info)}
                                                <span>
                                                    {tr.t_counts("ledger-dropped", &[("count", dropped)])}
                                                </span>
                                            </p>
                                        }
                                    })}
                                <AdvancedOnly>
                                    <div class="list-tools">
                                        <label class="visually-hidden" for="ledger-search">
                                            {tr.t("ledger-search")}
                                        </label>
                                        <input
                                            id="ledger-search"
                                            class="input"
                                            type="search"
                                            autocomplete="off"
                                            spellcheck="false"
                                            placeholder=tr.t("ledger-search")
                                            prop:value=move || host_search.get()
                                            on:input=move |ev| host_search.set(event_target_value(&ev))
                                        />
                                        <div class="filters" role="group" aria-label=tr.t("ledger-filter-purpose")>
                                            <button
                                                type="button"
                                                class="filter-pill"
                                                class:active=move || purpose_filter.get().is_none()
                                                aria-pressed=move || purpose_filter.get().is_none().to_string()
                                                on:click=move |_| purpose_filter.set(None)
                                            >
                                                {tr.t("filter-all")}
                                            </button>
                                            {Purpose::ALL
                                                .into_iter()
                                                .filter(|p| entries.iter().any(|e| e.purpose == *p))
                                                .map(|p| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="filter-pill"
                                                            class:active=move || purpose_filter.get() == Some(p)
                                                            aria-pressed=move || (purpose_filter.get() == Some(p)).to_string()
                                                            on:click=move |_| purpose_filter.set(Some(p))
                                                        >
                                                            {tr.t(p.message_id())}
                                                        </button>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </div>
                                    {
                                        let entries = entries.clone();
                                        move || {
                                            let needle = host_search.get().trim().to_lowercase();
                                            let only = purpose_filter.get();
                                            let shown: Vec<LedgerEntry> = entries
                                                .iter()
                                                .filter(|e| only.is_none_or(|p| p == e.purpose))
                                                .filter(|e| needle.is_empty() || e.host.to_lowercase().contains(&needle))
                                                .cloned()
                                                .collect();
                                            if shown.is_empty() {
                                                view! { <p class="muted">{tr.t("filter-no-match")}</p> }.into_any()
                                            } else {
                                                requests_table(tr, &shown, show_all).into_any()
                                            }
                                        }
                                    }
                                    <p class="subtle small">{tr.t("ledger-sizes-note")}</p>
                                </AdvancedOnly>
                                <div class="btn-row">
                                    <button type="button" class="btn btn-outline btn-sm" on:click=clear>
                                        {tr.t("ledger-clear")}
                                    </button>
                                </div>
                            }
                                .into_any()
                        }}
                    </section>

                    // A setting that changes what leaves the computer is visible in both views.
                    {host_sites_on
                        .then(|| {
                            view! {
                                <p class="banner banner-warning" role="note">
                                    {icon(Icon::Warning)}
                                    <span>{tr.t("profiles-host-sites-on")}</span>
                                </p>
                            }
                        })}
                    <AdvancedOnly>
                    <section class="card" aria-labelledby="ledger-allowed-title">
                        <h2 id="ledger-allowed-title">{tr.t("ledger-allowed-title")}</h2>
                        <p>{tr.t("ledger-allowed-intro")}</p>
                        <h3>{tr.t("ledger-allowed-lookups")}</h3>
                        <ul class="ledger-totals">
                            {lookup_hosts.clone()
                                .into_iter()
                                .map(|allowed| {
                                    let what = allowed
                                        .purpose
                                        .map(|p| {
                                            tr.t_strings(
                                                "ledger-allowed-line",
                                                &[
                                                    ("purpose", tr.t(p.message_id())),
                                                    ("data", tr.t(p.data_sent().message_id())),
                                                ],
                                            )
                                        })
                                        .unwrap_or_default();
                                    view! {
                                        <li>
                                            <strong translate="no">{allowed.host}</strong>
                                            <span>{what}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                        <h3>{tr.t("ledger-allowed-usernames")}</h3>
                        <p>{tr.t_counts("ledger-allowed-usernames-intro", &[("count", site_count)])}</p>
                        <details>
                            <summary>
                                {tr.t_counts("ledger-allowed-show-sites", &[("count", site_count)])}
                            </summary>
                            {host_list(username_hosts.clone())}
                        </details>
                        <h3>{tr.t("ledger-allowed-host-sites")}</h3>
                        <p class="banner" class:banner-warning=host_sites_on class:banner-info=!host_sites_on role="note">
                            {icon(if host_sites_on { Icon::Warning } else { Icon::Info })}
                            <span>
                                {tr
                                    .t_counts(
                                        if host_sites_on {
                                            "ledger-host-sites-on"
                                        } else {
                                            "ledger-host-sites-off"
                                        },
                                        &[("count", pattern_count)],
                                    )}
                            </span>
                        </p>
                        <details>
                            <summary>
                                {tr.t_counts("ledger-allowed-show-sites", &[("count", pattern_count)])}
                            </summary>
                            {host_list(patterns.clone())}
                        </details>
                        <p class="subtle small">{tr.t("ledger-allowed-nothing-else")}</p>
                    </section>
                    </AdvancedOnly>
                }
                    .into_any()
            }}
        </PageFrame>
    }
}
