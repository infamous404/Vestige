//! Best-practices page: trusted tools, habits and official sources, from the owner-editable
//! data file. Text only; Vestige never runs, installs or downloads anything from here.
//!
//! Links never navigate the window. "Open the page" first shows which site it leads to and
//! that it leaves Vestige; only "Open in my browser" asks the backend to hand that entry's link
//! (by id) to the default browser.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::connections::Localized;
use vestige_core::practices::{OpenSource, Practice, PracticeCategory, link_host};
use vestige_i18n::Locale;

use crate::app::Errors;
use crate::display::{AdvancedOnly, SimpleOnly, use_advanced};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

fn text(tr: Tr, t: &Localized) -> String {
    match tr.locale.get() {
        Locale::FrCa => t.fr.clone(),
        Locale::EnCa => t.en.clone(),
    }
}

fn open_source_key(o: OpenSource) -> &'static str {
    match o {
        OpenSource::Yes => "bp-open-source-yes",
        OpenSource::Partly => "bp-open-source-partly",
        OpenSource::No => "bp-open-source-no",
        OpenSource::NotApplicable => "bp-open-source-not-applicable",
    }
}

fn entry_view(tr: Tr, p: Practice) -> impl IntoView {
    let errors = Errors::get();
    let asking = RwSignal::new(false);
    let opened = RwSignal::new(false);
    let p = StoredValue::new(p);
    let french = move || tr.locale.get() == Locale::FrCa;
    let link = move || {
        p.with_value(|p| {
            if french() {
                p.url_fr.clone().unwrap_or_else(|| p.url.clone())
            } else {
                p.url.clone()
            }
        })
    };
    let open = move |_| {
        let id = p.with_value(|p| p.id.clone());
        let fr = french();
        spawn_local(async move {
            match ipc::open_practice_link(id, fr).await {
                Ok(()) => {
                    asking.set(false);
                    opened.set(true);
                }
                Err(e) => errors.0.set(Some(e.message_id())),
            }
        });
    };
    let title_id = p.with_value(|p| format!("bp-{}", p.id));
    let labelled_by = title_id.clone();
    view! {
        <article class="card bp-entry" aria-labelledby=labelled_by>
            <h3 id=title_id>{p.with_value(|p| p.name.clone())}</h3>
            {move || {
                p.with_value(|p| p.warning.clone())
                    .map(|w| {
                        view! {
                            <p class="callout callout-warning bp-warning" role="note">
                                {icon(Icon::Warning)} <span>{text(tr, &w)}</span>
                            </p>
                        }
                    })
            }}
            <p>{move || p.with_value(|p| text(tr, &p.purpose))}</p>
            <AdvancedOnly>
            <dl class="conn-advanced bp-facts">
                <dt>{move || tr.t("bp-open-source")}</dt>
                <dd>{move || tr.t(p.with_value(|p| open_source_key(p.open_source)))}</dd>
                    <dt>{move || tr.t("bp-licence")}</dt>
                    <dd>{p.with_value(|p| p.licence.clone())}</dd>
                    <dt>{move || tr.t("bp-maintenance")}</dt>
                    <dd>{move || p.with_value(|p| text(tr, &p.maintenance))}</dd>
                    <dt>{move || tr.t("bp-audit")}</dt>
                    <dd>{move || p.with_value(|p| text(tr, &p.audit))}</dd>
            </dl>
            </AdvancedOnly>
            <AdvancedOnly>
                <p class="subtle">
                    {move || {
                        tr.t_strings("bp-checked", &[("date", p.with_value(|p| p.last_verified.clone()))])
                    }}
                </p>
            </AdvancedOnly>
            <AdvancedOnly>
            <details class="bp-sources">
                <summary>{move || tr.t("bp-sources")}</summary>
                // Plain text, not links: these are the pages read to check the facts.
                <ul class="plain-list mono">
                    {p.with_value(|p| p.source.clone())
                        .into_iter()
                        .map(|s| view! { <li>{s}</li> })
                        .collect_view()}
                </ul>
            </details>
            </AdvancedOnly>
            <div class="bp-link">
                {move || {
                    if asking.get() {
                        view! {
                            <p class="banner banner-info" role="note">
                                {icon(Icon::External)}
                                <span>
                                    {tr.t_strings("bp-leave", &[("host", link_host(&link()).to_owned())])}
                                </span>
                            </p>
                            <div class="btn-row">
                                <button type="button" class="btn btn-primary" on:click=open>
                                    {tr.t("bp-continue")}
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-outline"
                                    on:click=move |_| asking.set(false)
                                >
                                    {tr.t("bp-cancel")}
                                </button>
                            </div>
                        }
                            .into_any()
                    } else {
                        view! {
                            <div class="btn-row">
                                <button
                                    type="button"
                                    class="btn btn-outline"
                                    on:click=move |_| {
                                        opened.set(false);
                                        asking.set(true);
                                    }
                                >
                                    {icon(Icon::External)}
                                    <span>{tr.t("bp-open")}</span>
                                </button>
                                {opened.get().then(|| view! { <span class="subtle">{tr.t("bp-opened")}</span> })}
                            </div>
                        }
                            .into_any()
                    }
                }}
            </div>
        </article>
    }
}

/// One category: its heading, the debloat warning where it applies, and its entries.
fn category_view(tr: Tr, cat: PracticeCategory, items: Vec<Practice>) -> impl IntoView {
    let heading = format!("section-{}", cat.title_id());
    let labelled_by = heading.clone();
    view! {
        <section class="bp-category" aria-labelledby=labelled_by>
            <h2 id=heading>{tr.t(cat.title_id())}</h2>
            {(cat == PracticeCategory::Debloat)
                .then(|| {
                    view! {
                        <div class="callout callout-warning bp-debloat" role="note">
                            <p class="callout-title">
                                {icon(Icon::Warning)} {tr.t("bp-debloat-title")}
                            </p>
                            <ul class="plain-list">
                                <li>{tr.t("bp-debloat-1")}</li>
                                <li>{tr.t("bp-debloat-2")}</li>
                                <li>{tr.t("bp-debloat-3")}</li>
                                <li>{tr.t("bp-debloat-4")}</li>
                            </ul>
                        </div>
                    }
                })}
            {items.into_iter().map(|p| entry_view(tr, p)).collect_view()}
        </section>
    }
}

/// Advanced search: name, purpose (current language) or licence contains the text.
fn matches_search(tr: Tr, p: &Practice, needle: &str) -> bool {
    needle.is_empty()
        || p.name.to_lowercase().contains(needle)
        || text(tr, &p.purpose).to_lowercase().contains(needle)
        || p.licence.to_lowercase().contains(needle)
}

#[component]
pub(crate) fn PracticesPage() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let advanced = use_advanced();
    let entries = RwSignal::new(Vec::<Practice>::new());
    // Simple: the open topic tile (None = the tiles). Advanced: search and filters. Local only,
    // reset when leaving the page.
    let topic = RwSignal::new(None::<PracticeCategory>);
    let search = RwSignal::new(String::new());
    let category = RwSignal::new(None::<PracticeCategory>);
    let open_source_only = RwSignal::new(false);
    spawn_local(async move {
        if let Some(list) = errors.loaded(ipc::best_practices().await) {
            entries.set(list);
        }
    });
    let by_category = move |cat: PracticeCategory| -> Vec<Practice> {
        entries.with(|all| all.iter().filter(|p| p.category == cat).cloned().collect())
    };

    view! {
        <div class="page-head">
            <h1>{move || tr.t(if advanced.get() { "nav-practices" } else { "simple-nav-learn" })}</h1>
        </div>
        <div class="stack">
            <p class="subtle">{move || tr.t("bp-intro")}</p>
            <super::walkthrough::HowItWorks />
            <AdvancedOnly>
                <section class="card" aria-labelledby="bp-how-title">
                    <h2 id="bp-how-title">{move || tr.t("bp-how-title")}</h2>
                    <ul class="plain-list">
                        {["bp-how-1", "bp-how-2", "bp-how-3", "bp-how-4", "bp-how-5", "bp-how-6"]
                            .into_iter()
                            .map(|k| view! { <li>{move || tr.t(k)}</li> })
                            .collect_view()}
                    </ul>
                </section>
            </AdvancedOnly>
            <SimpleOnly>
                {move || match topic.get() {
                    None => {
                        let tiles = PracticeCategory::ALL
                            .into_iter()
                            .filter_map(|cat| {
                                let count = by_category(cat).len() as u64;
                                (count > 0)
                                    .then(|| {
                                        view! {
                                            <li>
                                                <button
                                                    type="button"
                                                    class="topic-tile"
                                                    on:click=move |_| topic.set(Some(cat))
                                                >
                                                    <span class="topic-name">{tr.t(cat.title_id())}</span>
                                                    <span class="topic-count">
                                                        {tr.t_counts("simple-topic-count", &[("count", count)])}
                                                    </span>
                                                </button>
                                            </li>
                                        }
                                    })
                            })
                            .collect_view();
                        view! {
                            <ul class="topic-tiles">{tiles}</ul>
                            <details class="card simple-fold">
                                <summary>{tr.t("bp-how-title")}</summary>
                                <ul class="plain-list">
                                    {["bp-how-1", "bp-how-2", "bp-how-3", "bp-how-4", "bp-how-5", "bp-how-6"]
                                        .into_iter()
                                        .map(|k| view! { <li>{tr.t(k)}</li> })
                                        .collect_view()}
                                </ul>
                            </details>
                        }
                            .into_any()
                    }
                    Some(cat) => {
                        view! {
                            <p class="simple-links">
                                <button type="button" class="link-button" on:click=move |_| topic.set(None)>
                                    {tr.t("simple-all-topics")}
                                </button>
                            </p>
                            {category_view(tr, cat, by_category(cat))}
                        }
                            .into_any()
                    }
                }}
            </SimpleOnly>
            <AdvancedOnly>
                <div class="list-tools">
                    <label class="visually-hidden" for="bp-search">{move || tr.t("bp-search")}</label>
                    <input
                        id="bp-search"
                        class="input"
                        type="search"
                        autocomplete="off"
                        spellcheck="false"
                        placeholder=move || tr.t("bp-search")
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                    <div class="filters" role="group" aria-label=move || tr.t("bp-filter-category")>
                        <button
                            type="button"
                            class="filter-pill"
                            class:active=move || category.get().is_none()
                            aria-pressed=move || category.get().is_none().to_string()
                            on:click=move |_| category.set(None)
                        >
                            {move || tr.t("filter-all")}
                        </button>
                        {PracticeCategory::ALL
                            .into_iter()
                            .map(|cat| {
                                view! {
                                    <button
                                        type="button"
                                        class="filter-pill"
                                        class:active=move || category.get() == Some(cat)
                                        aria-pressed=move || (category.get() == Some(cat)).to_string()
                                        on:click=move |_| category.set(Some(cat))
                                    >
                                        {move || tr.t(cat.title_id())}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <label class="checkbox">
                        <input
                            type="checkbox"
                            prop:checked=move || open_source_only.get()
                            on:change=move |ev| open_source_only.set(event_target_checked(&ev))
                        />
                        <span>{move || tr.t("bp-filter-open-source")}</span>
                    </label>
                </div>
                {move || {
                    let needle = search.get().trim().to_lowercase();
                    let (only, open) = (category.get(), open_source_only.get());
                    let sections: Vec<(PracticeCategory, Vec<Practice>)> = PracticeCategory::ALL
                        .into_iter()
                        .filter(|cat| only.is_none_or(|c| c == *cat))
                        .map(|cat| {
                            let items = by_category(cat)
                                .into_iter()
                                .filter(|p| !open || p.open_source == OpenSource::Yes)
                                .filter(|p| matches_search(tr, p, &needle))
                                .collect::<Vec<_>>();
                            (cat, items)
                        })
                        // A category with no entries is hidden.
                        .filter(|(_, items)| !items.is_empty())
                        .collect();
                    if sections.is_empty() {
                        view! { <p class="muted">{tr.t("filter-no-match")}</p> }.into_any()
                    } else {
                        sections
                            .into_iter()
                            .map(|(cat, items)| category_view(tr, cat, items))
                            .collect_view()
                            .into_any()
                    }
                }}
            </AdvancedOnly>
        </div>
    }
}
