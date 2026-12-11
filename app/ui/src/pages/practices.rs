//! Best-practices page: trusted tools, habits and official sources, from the owner-editable
//! data file. Text only; Vestige never runs, installs or downloads anything from here.
//!
//! Links never navigate the window. "Open the page" first shows which site it leads to and
//! that it leaves Vestige; only "Open in my browser" asks the backend to hand that entry's link
//! (by id) to the default browser.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::connections::Localized;
use vestige_core::practices::{OpenSource, Platform, Practice, PracticeCategory, link_host};
use vestige_i18n::Locale;

use crate::app::Errors;
use crate::components::PageFrame;
use crate::display::AdvancedOnly;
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

/// "Open the page", then "this leaves Vestige" with "Open in my browser" and "Cancel". The
/// window sends only `id`; the backend opens the link it knows for that id. `link` gives the
/// address in the current language, to name its host; `name` names the button per page.
pub(crate) fn leave_link(
    tr: Tr,
    id: String,
    name: String,
    link: impl Fn(bool) -> String + Send + Sync + 'static,
    button: &'static str,
) -> impl IntoView {
    let errors = Errors::get();
    let asking = RwSignal::new(false);
    let opened = RwSignal::new(false);
    let id = StoredValue::new(id);
    let french = move || tr.locale.get() == Locale::FrCa;
    let open = move |_| {
        let id = id.get_value();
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
    view! {
        <div class="bp-link">
            {move || {
                if asking.get() {
                    view! {
                        <p class="banner banner-info" role="note">
                            {icon(Icon::External)}
                            <span>
                                {tr.t_strings("bp-leave", &[("host", link_host(&link(french())).to_owned())])}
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
                            // Several cards have this button: its name says which page.
                            <button
                                type="button"
                                class="btn btn-outline"
                                aria-label=tr.t_strings("bp-open-named", &[("name", name.clone())])
                                on:click=move |_| {
                                    opened.set(false);
                                    asking.set(true);
                                }
                            >
                                {icon(Icon::External)}
                                <span>{tr.t(button)}</span>
                            </button>
                            {opened.get().then(|| view! { <span class="subtle">{tr.t("bp-opened")}</span> })}
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

fn entry_view(tr: Tr, p: Practice) -> impl IntoView {
    let p = StoredValue::new(p);
    let link = move |french: bool| {
        p.with_value(|p| {
            if french {
                p.url_fr.clone().unwrap_or_else(|| p.url.clone())
            } else {
                p.url.clone()
            }
        })
    };
    let title_id = p.with_value(|p| format!("bp-{}", p.id));
    let labelled_by = title_id.clone();
    let names = |list: &[String]| list.join(", ");
    view! {
        <article class="card bp-entry" aria-labelledby=labelled_by>
            // A clear order: name, badges, description, what it replaces, warnings, details
            // (Advanced), then the button.
            <h3 id=title_id>{p.with_value(|p| p.name.clone())}</h3>
            <p class="bp-badges">
                {p.with_value(|p| p.draft)
                    .then(|| view! { <span class="bp-draft">{move || tr.t("bp-draft")}</span> })}
                {move || {
                    p.with_value(|p| p.region.clone())
                        .map(|r| {
                            view! {
                                <span class="badge badge-neutral">
                                    {tr.t_strings("bp-region", &[("region", text(tr, &r))])}
                                </span>
                            }
                        })
                }}
                {(p.with_value(|p| p.open_source) == OpenSource::Yes)
                    .then(|| view! { <span class="badge badge-neutral">{move || tr.t("bp-open-source")}</span> })}
            </p>
            <p class="bp-purpose">{move || p.with_value(|p| text(tr, &p.purpose))}</p>
            {move || {
                p.with_value(|p| (!p.replaces.is_empty()).then(|| names(&p.replaces)))
                    .map(|list| view! { <p class="bp-meta">{tr.t_strings("bp-replaces", &[("names", list)])}</p> })
            }}
            {p.with_value(|p| p.changes_device)
                .then(|| {
                    view! {
                        <p class="callout callout-warning bp-warning" role="note">
                            {icon(Icon::Warning)} <span>{move || tr.t("bp-changes-device")}</span>
                        </p>
                    }
                })}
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
            <AdvancedOnly>
            <dl class="conn-advanced bp-facts">
                {move || {
                    (!p.with_value(|p| p.platforms.is_empty()))
                        .then(|| {
                            let list = p.with_value(|p| {
                                p.platforms.iter().map(|pl| tr.t(pl.title_id())).collect::<Vec<_>>()
                            });
                            view! {
                                <dt>{tr.t("bp-platforms")}</dt>
                                <dd>{names(&list)}</dd>
                            }
                        })
                }}
                <dt>{move || tr.t("bp-open-source")}</dt>
                <dd>{move || tr.t(p.with_value(|p| open_source_key(p.open_source)))}</dd>
                    <dt>{move || tr.t("bp-licence")}</dt>
                    <dd>{p.with_value(|p| p.licence.clone())}</dd>
                    {p.with_value(|p| p.last_activity.clone())
                        .map(|day| {
                            view! {
                                <dt>{move || tr.t("bp-last-activity")}</dt>
                                <dd>{day}</dd>
                            }
                        })}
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
            {leave_link(
                tr,
                p.with_value(|p| p.id.clone()),
                p.with_value(|p| p.name.clone()),
                link,
                "bp-open",
            )}
        </article>
    }
}

/// The rights many privacy laws give, shown above the regulators of several regions.
fn rights_intro(tr: Tr) -> impl IntoView {
    view! {
        <div class="callout bp-rights" role="note">
            <p class="callout-title">{tr.t("bp-rights-title")}</p>
            <ul class="plain-list">
                {["bp-rights-1", "bp-rights-2", "bp-rights-3", "bp-rights-4"]
                    .into_iter()
                    .map(|k| view! { <li>{tr.t(k)}</li> })
                    .collect_view()}
            </ul>
            <p>{tr.t("bp-rights-5")}</p>
            <p class="subtle">{tr.t("bp-rights-6")}</p>
        </div>
    }
}

/// One category: its heading, the debloat warning or the rights summary where it applies, and
/// its entries.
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
            {(cat == PracticeCategory::Rights).then(|| rights_intro(tr))}
            <div class="bp-entries">
                {items.into_iter().map(|p| entry_view(tr, p)).collect_view()}
            </div>
        </section>
    }
}

/// Search: name, purpose (current language), what it replaces, region or licence contains the
/// text.
fn matches_search(tr: Tr, p: &Practice, needle: &str) -> bool {
    needle.is_empty()
        || p.name.to_lowercase().contains(needle)
        || text(tr, &p.purpose).to_lowercase().contains(needle)
        || p.replaces.iter().any(|r| r.to_lowercase().contains(needle))
        || p.region
            .as_ref()
            .is_some_and(|r| text(tr, r).to_lowercase().contains(needle))
        || p.licence.to_lowercase().contains(needle)
}

#[component]
pub(crate) fn PracticesPage() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let entries = RwSignal::new(Vec::<Practice>::new());
    // The open topic tile (None = the tiles) and a search, in both views; Advanced adds platform
    // and open-source filters. Local only, reset when leaving the page.
    let topic = RwSignal::new(None::<PracticeCategory>);
    let search = RwSignal::new(String::new());
    let advanced = crate::display::use_advanced();
    let open_source_only = RwSignal::new(false);
    let platform = RwSignal::new(None::<Platform>);
    spawn_local(async move {
        if let Some(list) = errors.loaded(ipc::best_practices().await) {
            entries.set(list);
        }
    });
    let by_category = move |cat: PracticeCategory| -> Vec<Practice> {
        entries.with(|all| all.iter().filter(|p| p.category == cat).cloned().collect())
    };

    view! {
        <PageFrame title="simple-nav-learn" purpose="page-purpose-learn">
            <div class="list-tools bp-tools">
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
                <AdvancedOnly>
                    <label class="field-inline">
                        <span>{move || tr.t("bp-filter-topic")}</span>
                        <select
                            class="input"
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                topic.set(PracticeCategory::ALL.into_iter().find(|c| c.title_id() == v));
                            }
                        >
                            <option value="" selected=move || topic.get().is_none()>
                                {move || tr.t("simple-all-topics")}
                            </option>
                            {PracticeCategory::ALL
                                .into_iter()
                                .map(|c| {
                                    view! {
                                        <option value=c.title_id() selected=move || topic.get() == Some(c)>
                                            {move || tr.t(c.title_id())}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </label>
                    <label class="field-inline">
                        <span>{move || tr.t("bp-filter-platform")}</span>
                        <select
                            class="input"
                            on:change=move |ev| {
                                let v = event_target_value(&ev);
                                platform.set(Platform::ALL.into_iter().find(|p| p.title_id() == v));
                            }
                        >
                            <option value="" selected=move || platform.get().is_none()>
                                {move || tr.t("bp-filter-platform-all")}
                            </option>
                            {Platform::ALL
                                .into_iter()
                                .map(|pl| {
                                    view! {
                                        <option value=pl.title_id() selected=move || platform.get() == Some(pl)>
                                            {move || tr.t(pl.title_id())}
                                        </option>
                                    }
                                })
                                .collect_view()}
                        </select>
                    </label>
                    <label class="checkbox checkbox-inline">
                        <input
                            type="checkbox"
                            prop:checked=move || open_source_only.get()
                            on:change=move |ev| open_source_only.set(event_target_checked(&ev))
                        />
                        <span>{move || tr.t("bp-filter-open-source")}</span>
                    </label>
                </AdvancedOnly>
            </div>
            // One layout for both views: topic tiles; a tile opens its topic. A search (both views)
            // or an Advanced filter lists the matching entries of every topic.
            {move || {
                let needle = search.get().trim().to_lowercase();
                let open = open_source_only.get() && advanced.get();
                let on = platform.get().filter(|_| advanced.get());
                let filtering = !needle.is_empty() || open || on.is_some();
                let keep = move |p: &Practice| {
                    (!open || p.open_source == OpenSource::Yes)
                        && on.is_none_or(|pl| p.platforms.contains(&pl))
                        && matches_search(tr, p, &needle)
                };
                if filtering || topic.get().is_some() {
                    let only = topic.get();
                    let sections: Vec<(PracticeCategory, Vec<Practice>)> = PracticeCategory::ALL
                        .into_iter()
                        .filter(|cat| only.is_none_or(|o| o == *cat))
                        .map(|cat| (cat, by_category(cat).into_iter().filter(|p| keep(p)).collect::<Vec<_>>()))
                        // A topic with no entries is hidden.
                        .filter(|(_, items)| !items.is_empty())
                        .collect();
                    let back = only.map(|_| {
                        view! {
                            <p class="simple-links">
                                <button type="button" class="link-button" on:click=move |_| topic.set(None)>
                                    {tr.t("simple-all-topics")}
                                </button>
                            </p>
                        }
                    });
                    let list = if sections.is_empty() {
                        view! { <p class="empty-note">{tr.t("filter-no-match")}</p> }.into_any()
                    } else {
                        sections
                            .into_iter()
                            .map(|(cat, items)| category_view(tr, cat, items))
                            .collect_view()
                            .into_any()
                    };
                    return view! { {back} {list} }.into_any();
                }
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
                view! { <ul class="topic-tiles">{tiles}</ul> }.into_any()
            }}
            // Tiles first; how Vestige works and how entries are chosen, folded below (both views).
            <super::walkthrough::HowItWorks />
            <details class="card simple-fold">
                <summary>{move || tr.t("bp-how-title")}</summary>
                <ul class="plain-list">
                    {["bp-how-1", "bp-how-2", "bp-how-3", "bp-how-4", "bp-how-5", "bp-how-6", "bp-how-7"]
                        .into_iter()
                        .map(|k| view! { <li>{move || tr.t(k)}</li> })
                        .collect_view()}
                </ul>
            </details>
            <p class="subtle small page-note">{move || tr.t("bp-intro")}</p>
        </PageFrame>
    }
}
