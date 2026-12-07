//! Clean a file (`docs/design/metadata.md`): drop files or a folder on the window, or "Choose
//! files"; see what each file reveals (Simple: one sentence per kind of detail; Advanced: every
//! field); then write clean copies next to the originals and see what was removed, kept or only
//! shown. Files are read on this computer; nothing is sent. The window never sees a path.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::clean::{Action, Finding, Group, groups};
use vestige_ipc::{CleanFile, CleanList};

use crate::app::{Errors, StatusCtx};
use crate::components::PageFrame;
use crate::display::{AdvancedOnly, SimpleOnly, use_advanced};
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

/// How often the page asks for the list (files dropped on the window arrive in the backend).
const POLL: Duration = Duration::from_millis(800);

/// The Simple sentence of a group (with the count where it matters).
fn sentence(tr: Tr, group: Group, count: usize, image: bool, video: bool) -> String {
    let n = count as u64;
    match group {
        Group::Place if video => tr.t("clean-group-place-video"),
        Group::Place if image => tr.t("clean-group-place"),
        Group::Place => tr.t("clean-group-place-doc"),
        Group::Dates => tr.t("clean-group-dates"),
        Group::Device => tr.t("clean-group-device"),
        Group::People => tr.t_counts("clean-group-people", &[("count", n)]),
        Group::Software => tr.t("clean-group-software"),
        Group::Thumbnail => tr.t("clean-group-thumbnail"),
        Group::Comments => tr.t("clean-group-comments"),
        Group::Changes => tr.t("clean-group-changes"),
        Group::Versions => tr.t("clean-group-versions"),
        Group::Extras => tr.t("clean-group-extras"),
        Group::Download => tr.t("clean-group-download"),
        Group::Colour => tr.t("clean-group-colour"),
    }
}

/// The GPS position, rounded for Simple ("30.26° N, 40.34° W"; in French "30,26° N, 40,34° O").
fn place(findings: &[Finding], french: bool) -> Option<String> {
    let f = findings
        .iter()
        .find(|f| {
            f.field == "GPS position"
                && f.location.ends_with("Exif")
                && !f.location.starts_with("thumbnail")
        })
        .or_else(|| findings.iter().find(|f| f.field == "GPS position"))?;
    let parts: Vec<String> = f
        .value
        .split(", ")
        .map(|p| {
            let (num, rest) = p.split_once('°').unwrap_or((p, ""));
            num.parse::<f64>().map_or_else(
                |_| p.to_owned(),
                |v| {
                    let text = format!("{v:.2}°{rest}");
                    if french {
                        text.replace('.', ",").replace(" W", " O")
                    } else {
                        text
                    }
                },
            )
        })
        .collect();
    Some(parts.join(", "))
}

fn action_key(action: Action, cleaned: bool) -> &'static str {
    match (action, cleaned) {
        (Action::Remove, true) => "clean-removed",
        (Action::Remove, false) => "clean-will-remove",
        (Action::Keep, _) => "clean-kept",
        (Action::Report, _) => "clean-not-removable",
    }
}

#[component]
pub(crate) fn CleanPage() -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let list = RwSignal::new(CleanList::default());
    let busy = RwSignal::new(false);
    let windows = use_context::<StatusCtx>()
        .and_then(|StatusCtx(s)| s.get_untracked())
        .is_none_or(|s| s.keychain == vestige_ipc::Keychain::WindowsCredentialManager);

    spawn_local(async move {
        if let Some(l) = errors.loaded(ipc::clean_page(true).await) {
            list.set(l);
        }
    });
    let poll = move || {
        spawn_local(async move {
            // The list can be large: fetch it only when the backend says it changed.
            if ipc::clean_revision()
                .await
                .is_ok_and(|r| r != list.with_untracked(|l| l.revision))
                && let Ok(l) = ipc::clean_list().await
            {
                list.set(l);
            }
        });
    };
    if let Ok(handle) = set_interval_with_handle(poll, POLL) {
        on_cleanup(move || handle.clear());
    }
    on_cleanup(move || {
        spawn_local(async move {
            let _ = ipc::clean_page(false).await;
        })
    });

    let choose = move |_| {
        spawn_local(async move {
            if let Some(l) = errors.loaded(ipc::clean_choose().await) {
                list.set(l);
            }
        });
    };
    let run = move |ids: Option<Vec<u32>>| {
        busy.set(true);
        let locale = tr.locale.get_untracked().tag().to_owned();
        spawn_local(async move {
            if let Some(l) = errors.loaded(ipc::clean_run(ids, locale).await) {
                list.set(l);
            }
            busy.set(false);
        });
    };
    let to_clean = move || {
        list.with(|l| {
            l.files
                .iter()
                .filter(|f| {
                    f.result.is_none()
                        && f.problem.is_none()
                        && f.findings.iter().any(|x| x.action == Action::Remove)
                })
                .count()
        })
    };
    let clear = move |_| {
        spawn_local(async move {
            if let Some(l) = errors.loaded(ipc::clean_clear().await) {
                list.set(l);
            }
        });
    };

    view! {
        <PageFrame title="simple-nav-clean" purpose="page-purpose-clean">
            <div class="stack clean">
                <Show when=move || list.with(|l| l.demo)>
                    <p class="banner banner-warning" role="note">
                        {icon(Icon::Sparkles)} <span>{move || tr.t("clean-demo")}</span>
                    </p>
                </Show>
                <section class="card drop-zone" aria-labelledby="drop-title">
                    <h2 id="drop-title">{move || tr.t("clean-drop")}</h2>
                    <p class="subtle">{move || tr.t("clean-formats")}</p>
                    <div class="drop-actions">
                        <button type="button" class="btn btn-outline" on:click=choose>
                            {move || tr.t("clean-choose")}
                        </button>
                    </div>
                    <p class="note small">{move || tr.t("clean-nothing-sent")}</p>
                </section>
                <Show when=move || list.with(|l| l.truncated)>
                    <p class="banner banner-info" role="note">{move || tr.t("clean-truncated")}</p>
                </Show>

                <Show when=move || list.with(|l| !l.files.is_empty())>
                    <div class="check-row">
                        <button
                            type="button"
                            class="btn btn-main btn-primary"
                            disabled=move || to_clean() == 0 || busy.get()
                            aria-describedby="clean-why"
                            on:click=move |_| run(None)
                        >
                            {move || tr.t_counts("clean-button", &[("count", to_clean() as u64)])}
                        </button>
                        <p id="clean-why" class="reason" aria-live="polite">
                            {move || {
                                if busy.get() {
                                    tr.t("clean-busy")
                                } else if to_clean() == 0
                                    && list.with(|l| l.files.iter().all(|f| f.result.is_none() && f.problem.is_some()))
                                {
                                    tr.t("clean-nothing-readable")
                                } else if to_clean() == 0 {
                                    tr.t("clean-nothing-to-do")
                                } else {
                                    tr.t("clean-copy-note")
                                }
                            }}
                        </p>
                    </div>
                    // Demo mode always shows its samples: emptying the list would only refill it.
                    <button type="button" class="link-button" hidden=move || list.with(|l| l.demo) on:click=clear>
                        {move || tr.t("clean-clear")}
                    </button>
                </Show>

                <For
                    each=move || list.get().files
                    key=|f| (f.id, f.result.is_some(), f.findings.len())
                    children=move |f| view! { <FileCard file=f list=list run=run /> }
                />

                <details class="card clean-limits" open=use_advanced().get_untracked()>
                    <summary>{move || tr.t("clean-limits-title")}</summary>
                    <ul>
                        <li>{move || tr.t("clean-limit-visible")}</li>
                        <li>{move || tr.t("clean-limit-colour")}</li>
                        <li>{move || tr.t("clean-limit-copies")}</li>
                        <li>{move || tr.t("clean-limit-pdf")}</li>
                        <li>{move || tr.t("clean-limit-office")}</li>
                        <li>{move || tr.t("clean-limit-video")}</li>
                        // Windows only: Linux has no "downloaded from the internet" mark.
                        {windows.then(|| view! { <li>{move || tr.t("clean-limit-download")}</li> })}
                    </ul>
                </details>
            </div>
        </PageFrame>
    }
}

#[component]
fn FileCard(
    file: CleanFile,
    list: RwSignal<CleanList>,
    run: impl Fn(Option<Vec<u32>>) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let tr = use_tr();
    let errors = Errors::get();
    let advanced = use_advanced();
    let file = StoredValue::new(file);
    let id = file.with_value(|f| f.id);
    let title_id = format!("clean-file-{id}");
    let labelled = title_id.clone();
    let image = file.with_value(|f| f.format.is_some_and(|x| x.is_image()));
    let video = file.with_value(|f| f.format.is_some_and(|x| x.is_video()));
    let cleaned = file.with_value(|f| f.result.as_ref().is_some_and(|r| r.problem.is_none()));
    let remove = move |_| {
        spawn_local(async move {
            if let Some(l) = errors.loaded(ipc::clean_remove(id).await) {
                list.set(l);
            }
        });
    };
    let removable = file.with_value(|f| f.findings.iter().any(|x| x.action == Action::Remove));
    let header = move || {
        file.with_value(|f| {
            let format = f.format.map(|x| x.label()).unwrap_or("");
            let size = if f.size > 0 {
                format!(" · {}", tr.with(|i18n| i18n.size(f.size)))
            } else {
                String::new()
            };
            format!("{format}{size}")
        })
    };

    view! {
        <section class="card clean-file" aria-labelledby=labelled>
            <div class="clean-file-head">
                <h2 id=title_id>{file.with_value(|f| f.name.clone())}</h2>
                <span class="subtle small">{header}</span>
                <button
                    type="button"
                    class="info-remove"
                    aria-label=move || tr.t_strings("clean-remove-file", &[("name", file.with_value(|f| f.name.clone()))])
                    on:click=remove
                >
                    "×"
                </button>
            </div>
            {move || file.with_value(|f| f.problem).map(|p| view! { <p class="error">{tr.t(p.message_id())}</p> })}

            // Simple: one sentence per kind of detail, and the place as text.
            <SimpleOnly>
                {move || {
                    file.with_value(|f| {
                        if f.problem.is_some() {
                            return ().into_any();
                        }
                        let gs = groups(&f.findings);
                        if gs.iter().all(|(g, _)| matches!(g, Group::Colour)) {
                            return view! { <p class="simple-line">{tr.t("clean-nothing-found")}</p> }.into_any();
                        }
                        // Distinct names: the same name in Exif, XMP and IPTC counts once.
                        let people = f
                            .findings
                            .iter()
                            .filter(|x| x.group == Group::People)
                            .map(|x| x.value.as_str())
                            .collect::<std::collections::BTreeSet<_>>()
                            .len();
                        let lines: Vec<String> = gs
                            .iter()
                            .filter(|(g, _)| *g != Group::Colour)
                            .map(|(g, n)| sentence(tr, *g, if *g == Group::People { people } else { *n }, image, video))
                            .collect();
                        let where_ = place(&f.findings, tr.locale.get() == vestige_i18n::Locale::FrCa).map(|p| tr.t_strings("clean-place-text", &[("place", p)]));
                        view! {
                            <div class="explain-lines">
                                {lines.into_iter().map(|l| view! { <p>{l}</p> }).collect_view()}
                                {where_.map(|w| view! { <p class="clean-place">{w}</p> })}
                            </div>
                        }
                        .into_any()
                    })
                }}
            </SimpleOnly>

            // Advanced: every field, and what cleaning does (or did) with it.
            <AdvancedOnly>
                <div class="table-wrap">
                    <table class="clean-table">
                        <thead>
                            <tr>
                                <th scope="col">{move || tr.t("clean-col-group")}</th>
                                <th scope="col">{move || tr.t("clean-col-field")}</th>
                                <th scope="col">{move || tr.t("clean-col-value")}</th>
                                <th scope="col">{move || tr.t("clean-col-where")}</th>
                                <th scope="col">{move || tr.t("clean-col-copy")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                file.with_value(|f| {
                                    f.findings
                                        .iter()
                                        .map(|x| {
                                            let (g, field, value, loc, act) = (x.group, x.field.clone(), x.value.clone(), x.location.clone(), x.action);
                                            view! {
                                                <tr class:kept=act != Action::Remove>
                                                    <td>{tr.t(g.message_id())}</td>
                                                    <td class="mono">{tr.with(|i18n| i18n.clean_text(&field))}</td>
                                                    <td class="clean-value">{tr.with(|i18n| i18n.clean_text(&value))}</td>
                                                    <td class="subtle">{tr.with(|i18n| i18n.clean_text(&loc))}</td>
                                                    <td>{tr.t(action_key(act, cleaned))}</td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()
                                })
                            }}
                        </tbody>
                    </table>
                </div>
                <Show when=move || removable && !cleaned && file.with_value(|f| f.result.is_none())>
                    <button type="button" class="btn btn-outline btn-sm" on:click=move |_| run(Some(vec![id]))>
                        {move || tr.t("clean-button-one")}
                    </button>
                </Show>
            </AdvancedOnly>

            {move || {
                file.with_value(|f| {
                    f.result.as_ref().map(|r| match r.problem {
                        Some(p) => view! { <p class="error" role="alert">{tr.t(p.message_id())}</p> }.into_any(),
                        None => {
                            let done = match &r.name {
                                Some(n) => tr.t_strings("clean-done", &[("name", n.clone())]),
                                None => tr.t("clean-done-demo"),
                            };
                            let kept = r.after.iter().filter(|x| x.action != Action::Remove).count();
                            view! {
                                <div class="clean-result" role="status">
                                    <p class="simple-line">{icon(Icon::Check)} " " {done}</p>
                                    <p>{tr.t("clean-verified")}</p>
                                    {(kept > 0 && advanced.get_untracked()).then(|| view! { <p class="subtle small">{tr.t_counts("clean-kept-count", &[("count", kept as u64)])}</p> })}
                                </div>
                            }
                            .into_any()
                        }
                    })
                })
            }}
        </section>
    }
}
