//! Firewall tab of My computer (`docs/design/traffic.md`, section 12): the firewall's state and
//! rules in plain words, read-only. Nothing is read before "Look at my firewall": the read is
//! only in [`look`], which needs a [`FirewallClick`] made from a click (guard test). The result
//! lives in this page's state only. Vestige never changes a rule.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::firewall::{FirewallReport, NetworkType, Rule, Tool};

use crate::display::AdvancedOnly;
use crate::i18n::{Tr, use_tr};
use crate::icons::{Icon, icon};
use crate::ipc;

/// Proof that the person clicked "Look at my firewall" or "Look again". Made only here.
pub(crate) struct FirewallClick(());

impl FirewallClick {
    fn clicked(_click: &leptos::ev::MouseEvent) -> Self {
        Self(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    All,
    In,
    Out,
}

impl Direction {
    const ALL: [Self; 3] = [Self::All, Self::In, Self::Out];

    fn message_id(self) -> &'static str {
        match self {
            Self::All => "firewall-filter-all",
            Self::In => "firewall-filter-in",
            Self::Out => "firewall-filter-out",
        }
    }
}

/// Reads the firewall settings once: the only place that does.
fn look(
    _click: FirewallClick,
    report: RwSignal<Option<Result<FirewallReport, ()>>>,
    loading: RwSignal<bool>,
) {
    loading.set(true);
    spawn_local(async move {
        let result = ipc::firewall_status().await.map_err(|_| ());
        report.try_set(Some(result));
        loading.try_set(false);
    });
}

fn network_name(tr: Tr, n: NetworkType) -> String {
    tr.t(match n {
        NetworkType::Domain => "firewall-network-domain",
        NetworkType::Private => "firewall-network-private",
        NetworkType::Public => "firewall-network-public",
    })
}

fn on_off(tr: Tr, value: Option<bool>) -> String {
    tr.t(match value {
        Some(true) => "firewall-on",
        Some(false) => "firewall-off",
        None => "firewall-unknown",
    })
}

fn tool_text(tr: Tr, t: &Tool) -> String {
    match t {
        Tool::WindowsFirewall => tr.t("firewall-tool-windows"),
        Tool::Ufw { enabled } => tr.t(match enabled {
            Some(true) => "firewall-tool-ufw-on",
            Some(false) => "firewall-tool-ufw-off",
            None => "firewall-tool-ufw-unknown",
        }),
        Tool::Firewalld { default_zone } => tr.t_strings(
            "firewall-tool-firewalld",
            &[(
                "zone",
                default_zone
                    .clone()
                    .unwrap_or_else(|| tr.t("firewall-unknown")),
            )],
        ),
        Tool::Nftables {
            config,
            starts_with_system,
        } => {
            let state = tr.t(match (config, starts_with_system) {
                (true, true) => "firewall-nft-starts",
                (true, false) => "firewall-nft-config",
                _ => "firewall-nft-starts-only",
            });
            tr.t_strings("firewall-tool-nftables", &[("state", state)])
        }
    }
}

/// "Allows incoming · TCP 27015 · game.exe · Private network".
fn rule_line(tr: Tr, r: &Rule) -> String {
    let mut parts = vec![format!(
        "{} {}",
        tr.t(if r.allow {
            "firewall-rule-allow"
        } else {
            "firewall-rule-block"
        }),
        tr.t(if r.inbound {
            "firewall-rule-in"
        } else {
            "firewall-rule-out"
        })
    )];
    parts.push(match (&r.protocol, &r.ports) {
        (Some(p), Some(ports)) => format!("{p} {ports}"),
        (Some(p), None) => format!("{p}, {}", tr.t("firewall-rule-any-port")),
        (None, Some(ports)) => ports.clone(),
        (None, None) => tr.t("firewall-rule-any-port"),
    });
    parts.push(
        r.program
            .as_deref()
            .map(|p| p.rsplit(['\\', '/']).next().unwrap_or(p).to_owned())
            .unwrap_or_else(|| tr.t("firewall-rule-any-program")),
    );
    parts.push(if r.networks.is_empty() {
        tr.t("firewall-rule-networks-all")
    } else {
        let names: Vec<String> = r.networks.iter().map(|&n| network_name(tr, n)).collect();
        tr.with(|i| i.list(&names))
    });
    if !r.active {
        parts.push(tr.t("firewall-rule-off"));
    }
    parts.join(" · ")
}

fn report_view(
    tr: Tr,
    r: FirewallReport,
    search: RwSignal<String>,
    direction: RwSignal<Direction>,
) -> AnyView {
    let summary = r.summary();
    let lines = tr.with(|i| i.explain_lines(Subject::Firewall(&summary)));
    let (headline, rest) = lines
        .split_first()
        .map_or((String::new(), Vec::new()), |(h, rest)| {
            (h.clone(), rest.to_vec())
        });
    let rules = StoredValue::new(r.rules.clone());
    let has_rules = !r.rules.is_empty();
    view! {
        {r
            .demo
            .then(|| {
                view! {
                    <p class="banner banner-warning" role="note">
                        {icon(Icon::Sparkles)} <span>{tr.t("firewall-demo")}</span>
                    </p>
                }
            })}
        <section class="card" aria-labelledby="firewall-title">
            <h2 id="firewall-title">{tr.t("firewall-title")}</h2>
            <p class="simple-headline" aria-live="polite">{headline}</p>
            <div class="explain-lines">
                {rest.into_iter().map(|l| view! { <p>{l}</p> }).collect_view()}
            </div>
            <p class="subtle">{tr.t("firewall-never-changes")}</p>
        </section>
        <AdvancedOnly>
            <section class="card" aria-labelledby="firewall-tools-title">
                <h2 id="firewall-tools-title">{tr.t("firewall-tools-title")}</h2>
                {if r.tools.is_empty() {
                    view! { <p class="muted">{tr.t("firewall-tools-none")}</p> }.into_any()
                } else {
                    view! {
                        <ul class="plain-list">
                            {r.tools.iter().map(|t| view! { <li>{tool_text(tr, t)}</li> }).collect_view()}
                        </ul>
                    }
                        .into_any()
                }}
                {(!r.profiles.is_empty())
                    .then(|| {
                        view! {
                            <h3 class="small-heading">{tr.t("firewall-profiles-title")}</h3>
                            <ul class="plain-list">
                                {r
                                    .profiles
                                    .iter()
                                    .map(|p| {
                                        let inbound = p.blocks_inbound.map(|b| {
                                            tr.t(if b { "firewall-blocks-inbound" } else { "firewall-allows-inbound" })
                                        });
                                        let outbound = (p.blocks_outbound == Some(true))
                                            .then(|| tr.t("firewall-blocks-outbound"));
                                        view! {
                                            <li>
                                                <strong>
                                                    {tr.t_strings(
                                                        "firewall-profile-state",
                                                        &[("network", network_name(tr, p.network)), ("state", on_off(tr, p.enabled))],
                                                    )}
                                                </strong>
                                                {inbound.map(|t| view! { <br /><span class="subtle">{t}</span> })}
                                                {outbound.map(|t| view! { <br /><span class="subtle">{t}</span> })}
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                    })}
            </section>
            <section class="card" aria-labelledby="firewall-rules-title">
                <h2 id="firewall-rules-title">{tr.t("firewall-rules-title")}</h2>
                {if has_rules {
                    view! {
                        <div class="list-tools">
                            <label class="visually-hidden" for="firewall-search">
                                {move || tr.t("conn-search")}
                            </label>
                            <input
                                id="firewall-search"
                                class="input"
                                type="search"
                                autocomplete="off"
                                spellcheck="false"
                                placeholder=move || tr.t("conn-search")
                                prop:value=move || search.get()
                                on:input=move |ev| search.set(event_target_value(&ev))
                            />
                            {super::connections::pills(
                                tr,
                                "firewall-filter-direction",
                                &Direction::ALL,
                                Direction::message_id,
                                direction,
                            )}
                        </div>
                        {move || {
                            let needle = search.get().trim().to_lowercase();
                            let dir = direction.get();
                            let shown: Vec<Rule> = rules.with_value(|all| {
                                all.iter()
                                    .filter(|r| match dir {
                                        Direction::All => true,
                                        Direction::In => r.inbound,
                                        Direction::Out => !r.inbound,
                                    })
                                    .filter(|r| {
                                        needle.is_empty()
                                            || r.name.to_lowercase().contains(&needle)
                                            || r.program.as_deref().is_some_and(|p| p.to_lowercase().contains(&needle))
                                    })
                                    .cloned()
                                    .collect()
                            });
                            if shown.is_empty() {
                                view! { <p class="muted">{tr.t("filter-no-match")}</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="plain-list firewall-rules">
                                        {shown
                                            .into_iter()
                                            .map(|r| {
                                                view! {
                                                    <li class:muted=!r.active>
                                                        <strong>
                                                            {if r.name.is_empty() {
                                                                tr.t("firewall-rule-windows")
                                                            } else {
                                                                r.name.clone()
                                                            }}
                                                        </strong>
                                                        <br />
                                                        <span class="subtle">{rule_line(tr, &r)}</span>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                }
                                    .into_any()
                            }
                        }}
                    }
                        .into_any()
                } else {
                    view! { <p class="muted">{tr.t("firewall-rules-none")}</p> }.into_any()
                }}
            </section>
        </AdvancedOnly>
    }
    .into_any()
}

/// The Firewall tab. Its state is the page's: dropped when My computer is left.
#[component]
pub(crate) fn FirewallSection() -> impl IntoView {
    let tr = use_tr();
    let report = RwSignal::new(None::<Result<FirewallReport, ()>>);
    let loading = RwSignal::new(false);
    let search = RwSignal::new(String::new());
    let direction = RwSignal::new(Direction::All);
    let click =
        move |ev: leptos::ev::MouseEvent| look(FirewallClick::clicked(&ev), report, loading);
    view! {
        <Show
            when=move || report.with(Option::is_some) || loading.get()
            fallback=move || {
                view! {
                    <section class="card" aria-labelledby="firewall-ask-title">
                        <h2 id="firewall-ask-title">{move || tr.t("firewall-ask-title")}</h2>
                        <p>{move || tr.t("firewall-ask-body")}</p>
                        <div class="actions">
                            <button type="button" class="btn btn-primary btn-main" on:click=click>
                                {move || tr.t("firewall-ask-button")}
                            </button>
                        </div>
                    </section>
                }
            }
        >
            <div class="page-action">
                <button type="button" class="btn btn-outline" disabled=move || loading.get() on:click=click>
                    {icon(Icon::Refresh)}
                    <span>{move || tr.t("firewall-refresh")}</span>
                </button>
            </div>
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
            Some(Err(())) => view! {
                <p class="banner banner-danger" role="alert">
                    {icon(Icon::Warning)} <span>{tr.t("firewall-error")}</span>
                </p>
            }
            .into_any(),
            Some(Ok(r)) => report_view(tr, r, search, direction),
        }}
    }
}
