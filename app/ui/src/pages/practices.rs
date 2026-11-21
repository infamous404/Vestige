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
            <dl class="conn-advanced bp-facts">
                <dt>{move || tr.t("bp-open-source")}</dt>
                <dd>{move || tr.t(p.with_value(|p| open_source_key(p.open_source)))}</dd>
                <AdvancedOnly>
                    <dt>{move || tr.t("bp-licence")}</dt>
                    <dd>{p.with_value(|p| p.licence.clone())}</dd>
                    <dt>{move || tr.t("bp-maintenance")}</dt>
                    <dd>{move || p.with_value(|p| text(tr, &p.maintenance))}</dd>
                    <dt>{move || tr.t("bp-audit")}</dt>
                    <dd>{move || p.with_value(|p| text(tr, &p.audit))}</dd>
                </AdvancedOnly>
            </dl>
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

#[component]
pub(crate) fn PracticesPage() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let entries = RwSignal::new(Vec::<Practice>::new());
    spawn_local(async move {
        if let Some(list) = errors.loaded(ipc::best_practices().await) {
            entries.set(list);
        }
    });

    view! {
        <div class="page-head">
            <h1>{move || tr.t("nav-practices")}</h1>
        </div>
        <div class="stack">
            <p class="subtle">{move || tr.t("bp-intro")}</p>
            <super::walkthrough::HowItWorks />
            <section class="card" aria-labelledby="bp-how-title">
                <h2 id="bp-how-title">{move || tr.t("bp-how-title")}</h2>
                <ul class="plain-list">
                    {["bp-how-1", "bp-how-2", "bp-how-3", "bp-how-4", "bp-how-5", "bp-how-6"]
                        .into_iter()
                        .map(|k| view! { <li>{move || tr.t(k)}</li> })
                        .collect_view()}
                </ul>
            </section>
            {move || {
                let all = entries.get();
                PracticeCategory::ALL
                    .into_iter()
                    .filter_map(|cat| {
                        let items: Vec<Practice> = all
                            .iter()
                            .filter(|p| p.category == cat)
                            .cloned()
                            .collect();
                        // A category with no entries is hidden.
                        if items.is_empty() {
                            return None;
                        }
                        let heading = format!("section-{}", cat.title_id());
                        let labelled_by = heading.clone();
                        Some(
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
                            },
                        )
                    })
                    .collect_view()
            }}
        </div>
    }
}
