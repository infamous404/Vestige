//! Component gallery with FAKE data, compiled into development builds only, to review the look
//! of components before real scan results fill them (step 3b and later). English only.

use leptos::prelude::*;
use vestige_core::scoring::Level;

use crate::components::{ActionCard, ScoreGauge};
use crate::i18n::use_tr;
use crate::icons::{Icon, icon, icon_with_class};

struct FakeProfile {
    site: &'static str,
    handle: &'static str,
    details: u8,
}

const PROFILES: [FakeProfile; 4] = [
    FakeProfile {
        site: "ExampleSocial",
        handle: "@sample.user",
        details: 6,
    },
    FakeProfile {
        site: "DemoMarket",
        handle: "Member since 2019",
        details: 4,
    },
    FakeProfile {
        site: "SampleForum",
        handle: "sample_user_42",
        details: 3,
    },
    FakeProfile {
        site: "TestGames",
        handle: "Display name: Sample",
        details: 2,
    },
];

const FILTERS: [(&str, u8); 4] = [("All", 9), ("Social", 3), ("Shopping", 2), ("Forums", 4)];

#[component]
pub(crate) fn DesignPreview() -> impl IntoView {
    let tr = use_tr();
    let selected = RwSignal::new(0_usize);

    view! {
        <div class="page-head">
            <h1>{move || tr.t("nav-design-preview")}</h1>
        </div>
        <div class="stack">
            <p class="dev-note">{move || tr.t("design-preview-note")}</p>

            <div class="dash-top">
                <section class="card score-card">
                    <h2>{move || tr.t("card-score-title")}</h2>
                    <ScoreGauge score=Some(68) level=Some(Level::High) />
                </section>
                <section class="card card-glow summary-card">
                    <h2>{move || tr.t("card-summary-title")}</h2>
                    <p>
                        "Your email appears in 7 known breaches. Two of them exposed a password, and "
                        "four public profiles share your name and username, which makes your accounts "
                        "easy to link together."
                    </p>
                    <p class="callout-title">
                        {icon(Icon::Warning)} {move || tr.t("card-key-exposures")}
                    </p>
                    <div class="callout callout-warning">
                        <ul class="bullet-list">
                            <li>"A leaked password appears 3,120 times in breach lists."</li>
                            <li>"Your phone number and home address were exposed in ExampleShop (2025)."</li>
                            <li>"The same username links four of your public profiles."</li>
                        </ul>
                    </div>
                    <div class="btn-row">
                        <button type="button" class="btn btn-outline">
                            {move || tr.t("dashboard-view-plan")}
                        </button>
                        <button type="button" class="btn btn-primary">
                            {move || tr.t("dashboard-new-scan")}
                        </button>
                    </div>
                </section>
            </div>

            <section class="card plan-header">
                <p class="eyebrow">{icon(Icon::ActionPlan)} {move || tr.t("plan-eyebrow")}</p>
                <h1>{move || tr.t("plan-title")}</h1>
            </section>

            <ActionCard
                number=1
                title="Change the leaked password everywhere".to_owned()
                subtitle="It appears in breach lists, so attackers will try it on your other accounts."
                    .to_owned()
                resolved=true
                open=true
            >
                <p class="label">"Exposed data"</p>
                <div class="tags">
                    <span class="tag tag-danger">"Password"</span>
                    <span class="tag tag-danger">"Password hint"</span>
                    <span class="tag">"Home address"</span>
                    <span class="tag">"Date of birth"</span>
                    <span class="tag">"Name"</span>
                    <span class="tag">"Username"</span>
                    <span class="tag">"Gender"</span>
                </div>
                <div class="callout">
                    <p>"Use a password manager to create a different password for each site."</p>
                </div>
                <button type="button" class="btn btn-outline">"Open the guide"</button>
            </ActionCard>

            <ActionCard
                number=2
                title="Limit what your public profiles show".to_owned()
                subtitle="Four profiles show your name and username to anyone.".to_owned()
            >
                <p>"Details of this step."</p>
            </ActionCard>

            <section class="card profiles-card">
                <h2>"9 profiles found"</h2>
                <div class="filters" role="group" aria-label="Categories">
                    {FILTERS
                        .iter()
                        .enumerate()
                        .map(|(i, (name, count))| {
                            view! {
                                <button
                                    type="button"
                                    class="filter-pill"
                                    class:active=i == 0
                                    aria-pressed=(i == 0).to_string()
                                >
                                    {*name}
                                    <span class="count">{*count}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="profiles-layout">
                    <div class="profile-list">
                        {PROFILES
                            .iter()
                            .enumerate()
                            .map(|(i, p)| {
                                view! {
                                    <button
                                        type="button"
                                        class="profile-row"
                                        class:selected=move || selected.get() == i
                                        aria-pressed=move || (selected.get() == i).to_string()
                                        on:click=move |_| selected.set(i)
                                    >
                                        <span class="site-icon">{icon(Icon::Globe)}</span>
                                        <span class="who">
                                            <strong>{p.site}</strong>
                                            <span>{p.handle}</span>
                                        </span>
                                        <span class="link">
                                            {format!("Details ({})", p.details)}
                                            {icon_with_class(Icon::ChevronRight, "icon icon-sm")}
                                        </span>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <aside class="card card-raised details-panel" aria-label="Profile details">
                        <h3>{move || PROFILES[selected.get()].site}</h3>
                        <p class="section-label">"Risks found"</p>
                        <div class="risk-item">
                            <h4>"Name and username are public"</h4>
                            <p>"Anyone can match this profile to your other accounts."</p>
                        </div>
                        <div class="risk-item">
                            <h4>"Email address is visible"</h4>
                            <p>"Visible addresses attract spam and targeted phishing."</p>
                        </div>
                        <p class="section-label">"What you can do"</p>
                        <div class="step-item">
                            <h4>"Hide your full name"</h4>
                            <p>"Show a nickname instead of your real name."</p>
                            <span class="path">"App → Profile → Settings → Privacy → Name"</span>
                        </div>
                        <div class="step-item">
                            <h4>"Hide your email address"</h4>
                            <p>"Remove the address from your public profile."</p>
                            <span class="path">"App → Profile → Settings → Privacy → Email"</span>
                        </div>
                        <span class="link">
                            "Open the site " {icon_with_class(Icon::External, "icon icon-sm")}
                        </span>
                    </aside>
                </div>
            </section>
        </div>
    }
}
