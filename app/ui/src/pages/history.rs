//! History page: the score over time, what changed since the previous check, and the list of
//! past results (score, level, date and finding counts only: no address, username or profile
//! address is kept in the history).

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::history::{Changes, HistoryEntry, changes};
use vestige_core::scoring::Level;
use vestige_ipc::{HistoryItem, HistoryView};

use super::dashboard::format::{date_only, date_time};
use crate::app::Errors;
use crate::components::{LevelBadge, PageFrame};
use crate::display::{AdvancedOnly, SimpleOnly, use_advanced};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;
use crate::pages::shell::{Nav, Page};

fn badge(level: Level) -> (&'static str, &'static str) {
    match level {
        Level::Low => ("badge badge-low", "level-badge-low"),
        Level::Medium => ("badge badge-medium", "level-badge-medium"),
        Level::High => ("badge badge-high", "level-badge-high"),
    }
}

/// Advanced only: show every result, or one level (local, reset when leaving the page).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LevelFilter {
    All,
    Only(Level),
}

impl LevelFilter {
    const ALL: [Self; 4] = [
        Self::All,
        Self::Only(Level::Low),
        Self::Only(Level::Medium),
        Self::Only(Level::High),
    ];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "filter-all",
            Self::Only(level) => badge(level).1,
        }
    }

    fn matches(self, level: Level) -> bool {
        self == Self::All || self == Self::Only(level)
    }
}

/// Simple: one sentence comparing the two latest results (a lower score is better).
fn trend_key(entries: &[HistoryEntry]) -> Option<&'static str> {
    let [.., before, now] = entries else {
        return None;
    };
    Some(match now.score.cmp(&before.score) {
        std::cmp::Ordering::Less => "simple-trend-better",
        std::cmp::Ordering::Greater => "simple-trend-worse",
        std::cmp::Ordering::Equal => "simple-trend-same",
    })
}

/// Chart size (SVG user units).
const W: f64 = 640.0;
const H: f64 = 180.0;
const PAD_X: f64 = 36.0;
const PAD_Y: f64 = 26.0;

/// Position of entry `i` of `n` with `score` on the chart.
fn point(i: usize, n: usize, score: u8) -> (f64, f64) {
    #[allow(clippy::cast_precision_loss)] // a few hundred entries at most
    let x = if n < 2 {
        W / 2.0
    } else {
        PAD_X + (W - 2.0 * PAD_X) * i as f64 / (n - 1) as f64
    };
    let y = H - PAD_Y - (H - 2.0 * PAD_Y) * f64::from(score.min(100)) / 100.0;
    (x, y)
}

/// The score over time as a line. Described in words for screen readers.
fn trend(tr: Tr, entries: &[HistoryEntry]) -> impl IntoView {
    let n = entries.len();
    let points: Vec<(f64, f64)> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| point(i, n, e.score))
        .collect();
    let line = points
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let first = entries.first().map_or(0, |e| e.score);
    let last = entries.last().map_or(0, |e| e.score);
    let label = tr.t_strings(
        "history-trend-label",
        &[
            ("count", n.to_string()),
            ("first", first.to_string()),
            ("last", last.to_string()),
        ],
    );
    // The axis is the risk score: a higher line means more risk, never a better grade.
    let axis = tr.t("history-axis");
    let grid = [0_u8, 50, 100].map(|score| {
        let (_, y) = point(0, 2, score);
        view! {
            <line class="trend-grid" x1=PAD_X y1=y x2={W - PAD_X} y2=y />
            <text class="trend-axis" x={PAD_X - 8.0} y={y + 4.0} text-anchor="end">
                {score.to_string()}
            </text>
        }
    });
    // The first and last dates under the line, so it reads as time.
    let locale = tr.locale.get_untracked();
    let dates = [
        entries.first().map(|e| (e.scanned_at, PAD_X, "start")),
        entries
            .last()
            .filter(|_| n > 1)
            .map(|e| (e.scanned_at, W - PAD_X, "end")),
    ]
    .into_iter()
    .flatten()
    .map(|(at, x, anchor)| {
        let x = if n < 2 { W / 2.0 } else { x };
        let anchor = if n < 2 { "middle" } else { anchor };
        view! {
            <text class="trend-axis" x=x y={H - 4.0} text-anchor=anchor>
                {date_only(at, locale)}
            </text>
        }
    })
    .collect_view();
    view! {
        <svg class="trend" viewBox=format!("0 0 {W} {H}") role="img" aria-label=label>
            {dates}
            <text class="trend-axis trend-axis-title" x=PAD_X y="11">{axis}</text>
            {grid}
            <polyline class="trend-line" points=line />
            {points
                .into_iter()
                .map(|(x, y)| view! { <circle class="trend-dot" cx=x cy=y r="4" /> })
                .collect_view()}
        </svg>
    }
}

fn list_line(tr: Tr, key: &'static str, names: &[String]) -> Option<impl IntoView + use<>> {
    (!names.is_empty()).then(|| {
        let text = tr.t_strings(key, &[("names", tr.with(|i| i.list(names)))]);
        view! { <li>{text}</li> }
    })
}

/// What changed between the two most recent results.
fn changes_view(tr: Tr, c: Changes) -> impl IntoView {
    let points = u64::from(c.score_delta.unsigned_abs());
    let score = match c.score_delta {
        0 => tr.t("history-score-same"),
        d if d > 0 => tr.t_counts("history-score-up", &[("points", points)]),
        _ => tr.t_counts("history-score-down", &[("points", points)]),
    };
    let nothing = c.new_breaches.is_empty()
        && c.gone_breaches.is_empty()
        && c.new_profiles.is_empty()
        && c.gone_profiles.is_empty()
        && !c.password_now_found
        && !c.password_no_longer_found;
    view! {
        <p class="changes-score">{score}</p>
        <ul class="changes">
            {list_line(tr, "history-new-breaches", &c.new_breaches)}
            {list_line(tr, "history-gone-breaches", &c.gone_breaches)}
            {list_line(tr, "history-new-profiles", &c.new_profiles)}
            {list_line(tr, "history-gone-profiles", &c.gone_profiles)}
            {c.password_now_found.then(|| view! { <li>{tr.t("history-password-now")}</li> })}
            {c
                .password_no_longer_found
                .then(|| view! { <li>{tr.t("history-password-gone")}</li> })}
        </ul>
        {nothing.then(|| view! { <p class="subtle">{tr.t("history-changes-none")}</p> })}
        {c.weights_changed.then(|| view! { <p class="note">{tr.t("history-weights-changed")}</p> })}
    }
}

#[component]
pub(crate) fn HistoryPage() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let view_data = RwSignal::new(None::<HistoryView>);
    let confirm_clear = RwSignal::new(false);
    let level_filter = RwSignal::new(LevelFilter::All);
    let advanced = use_advanced();
    let Nav(page) = expect_context::<Nav>();

    spawn_local(async move {
        if let Some(h) = errors.loaded(ipc::get_history().await) {
            view_data.set(Some(h));
        }
    });

    let delete = move |id: i64| {
        spawn_local(async move {
            match ipc::delete_history_entry(id).await {
                Ok(h) => view_data.set(Some(h)),
                Err(_) => errors.save_failed(),
            }
        });
    };
    let clear = move |_| {
        confirm_clear.set(false);
        spawn_local(async move {
            match ipc::clear_history().await {
                Ok(h) => view_data.set(Some(h)),
                Err(_) => errors.save_failed(),
            }
        });
    };

    view! {
        <PageFrame title="simple-nav-history" purpose="page-purpose-history">
            <Show when=move || view_data.get().is_some_and(|h| h.demo)>
                <p class="banner banner-warning" role="note">
                    {icon(Icon::Sparkles)} <span>{move || tr.t("history-demo")}</span>
                </p>
            </Show>
            {move || {
                let Some(data) = view_data.get() else {
                    return ().into_any();
                };
                // Rebuilt when the language changes.
                let locale = tr.locale.get();
                if data.entries.is_empty() {
                    return view! {
                        <section class="card">
                            <p class="empty-note">{tr.t("history-empty")}</p>
                            {super::shell::go_to_dashboard()}
                        </section>
                    }
                        .into_any();
                }
                let entries: Vec<HistoryEntry> =
                    data.entries.iter().map(|i| i.entry.clone()).collect();
                let latest_change = (entries.len() >= 2)
                    .then(|| changes(&entries[entries.len() - 2], &entries[entries.len() - 1]));
                let demo = data.demo;
                let rows: Vec<HistoryItem> = data.entries.iter().rev().cloned().collect();
                let trend_line = trend_key(&entries);
                let counts: Vec<(LevelFilter, usize)> = LevelFilter::ALL
                    .into_iter()
                    .map(|f| (f, rows.iter().filter(|i| f.matches(i.entry.level)).count()))
                    .collect();
                view! {
                    <SimpleOnly>
                        <section class="card">
                            <p class="simple-headline">
                                {trend_line.map_or_else(|| tr.t("history-trend-one"), |key| tr.t(key))}
                            </p>
                        </section>
                    </SimpleOnly>
                    <AdvancedOnly>
                    <section class="card" aria-labelledby="trend-title">
                        <h2 id="trend-title">{tr.t("history-trend-title")}</h2>
                        {if entries.len() >= 2 {
                            trend(tr, &entries).into_any()
                        } else {
                            view! { <p class="subtle">{tr.t("history-trend-one")}</p> }.into_any()
                        }}
                    </section>
                    {latest_change
                        .clone()
                        .map(|c| {
                            view! {
                                <section class="card" aria-labelledby="changes-title">
                                    <h2 id="changes-title">{tr.t("history-changes-title")}</h2>
                                    {changes_view(tr, c)}
                                </section>
                            }
                        })}
                    </AdvancedOnly>
                    <section class="card" aria-labelledby="list-title">
                        <h2 id="list-title">{tr.t("history-list-title")}</h2>
                        <AdvancedOnly>
                            <div class="filters" role="group" aria-label=tr.t("history-filter")>
                                {counts
                                    .clone()
                                    .into_iter()
                                    .map(|(f, n)| {
                                        view! {
                                            <button
                                                type="button"
                                                class="filter-pill"
                                                class:active=move || level_filter.get() == f
                                                aria-pressed=move || (level_filter.get() == f).to_string()
                                                on:click=move |_| level_filter.set(f)
                                            >
                                                {tr.t(f.message_id())}
                                                <span class="count">{n}</span>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </AdvancedOnly>
                        <ul class="history-list">
                            {rows
                                .into_iter()
                                .map(|item| {
                                    let level = item.entry.level;
                                    // Advanced may filter by level; Simple always lists everything.
                                    let shown = move || !advanced.get() || level_filter.get().matches(level);
                                    let e = item.entry;
                                    let (class, key) = badge(e.level);
                                    let counts = tr
                                        .t_counts(
                                            "history-row-counts",
                                            &[
                                                ("breaches", e.breaches.len() as u64),
                                                ("profiles", e.profile_sites.len() as u64),
                                            ],
                                        );
                                    let when = date_time(e.scanned_at, locale);
                                    let aria = tr.t_strings("history-delete-entry", &[("date", when.clone())]);
                                    let none = tr.t("history-none");
                                    let list = |items: &[String]| {
                                        if items.is_empty() { none.clone() } else { items.join(", ") }
                                    };
                                    let technical = tr
                                        .t_strings(
                                            "history-row-technical",
                                            &[
                                                ("version", e.weights_version.to_string()),
                                                ("breaches", list(&e.breaches)),
                                                ("sites", list(&e.profile_sites)),
                                            ],
                                        );
                                    view! {
                                        <li class="history-row" class:hidden-row=move || !shown()>
                                            <AdvancedOnly>
                                                <span class="history-score">{e.score.to_string()}</span>
                                                <span class=class>{tr.t(key)}</span>
                                            </AdvancedOnly>
                                            <SimpleOnly>
                                                <LevelBadge level=level />
                                            </SimpleOnly>
                                            <span class="history-when">
                                                <strong>{when}</strong>
                                                <AdvancedOnly><span>{counts.clone()}</span></AdvancedOnly>
                                                <AdvancedOnly>
                                                    <span class="subtle small">{technical.clone()}</span>
                                                </AdvancedOnly>
                                            </span>
                                            {(!demo)
                                                .then(|| {
                                                    view! {
                                                        <AdvancedOnly>
                                                            <button
                                                                type="button"
                                                                class="btn btn-outline btn-sm"
                                                                aria-label=aria.clone()
                                                                on:click=move |_| delete(item.id)
                                                            >
                                                                {tr.t("history-delete")}
                                                            </button>
                                                        </AdvancedOnly>
                                                    }
                                                })}
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                        {(!demo)
                            .then(|| {
                                view! {
                                    <AdvancedOnly>
                                    <div class="btn-row">
                                        <Show
                                            when=move || confirm_clear.get()
                                            fallback=move || {
                                                view! {
                                                    <button
                                                        type="button"
                                                        class="btn btn-danger-outline"
                                                        on:click=move |_| confirm_clear.set(true)
                                                    >
                                                        {move || tr.t("history-clear")}
                                                    </button>
                                                }
                                            }
                                        >
                                            <span class="subtle">{move || tr.t("history-clear-confirm")}</span>
                                            <button type="button" class="btn btn-danger-outline" on:click=clear>
                                                {move || tr.t("history-clear-yes")}
                                            </button>
                                            <button
                                                type="button"
                                                class="btn btn-outline"
                                                on:click=move |_| confirm_clear.set(false)
                                            >
                                                {move || tr.t("history-cancel")}
                                            </button>
                                        </Show>
                                    </div>
                                    </AdvancedOnly>
                                }
                            })}
                    </section>
                    <SimpleOnly>
                        <p class="simple-links">
                            <button type="button" class="link-button" on:click=move |_| page.set(Page::Dashboard)>
                                {tr.t("simple-back-home")}
                            </button>
                        </p>
                    </SimpleOnly>
                }
                    .into_any()
            }}
            <AdvancedOnly>
                <p class="subtle small page-note">
                    {move || {
                        let months = view_data.get().map_or(24, |h| h.retention_months);
                        tr.t_counts("history-intro", &[("months", u64::from(months))])
                    }}
                </p>
            </AdvancedOnly>
        </PageFrame>
    }
}
