//! Manual diagnosis of the username check against the LIVE sites. Never run in CI.
//!
//! ```text
//! cargo run -p vestige-providers --example username_probe -- <made-up-handle>
//! ```
//!
//! Use a made-up handle that nobody owns (or one the owner approved). Prints, per site, the
//! outcome and the reason; the handle itself is never printed.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::collections::BTreeMap;

use vestige_providers::http::{OfflineSwitch, PoliteClient};
use vestige_providers::profiles::{
    CheckControl, SiteList, UsernameInput, check_usernames, http_config,
};

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let handle = std::env::args()
        .nth(1)
        .ok_or("usage: username_probe <made-up-handle>")?;
    let list = SiteList::bundled()?.without_username_in_host();
    let client = PoliteClient::new(http_config(&list), OfflineSwitch::new(false))?;
    let control = CheckControl::new();
    let users = [UsernameInput {
        username: handle,
        user_ref: "probe".into(),
    }];
    let started = std::time::Instant::now();
    let scan = check_usernames(&client, &list, &users, &control, 0).await;
    println!(
        "sites {} planned {} checked {} in {:?}",
        scan.sites,
        scan.planned,
        scan.checked,
        started.elapsed()
    );
    let mut by_outcome: BTreeMap<String, u32> = BTreeMap::new();
    for site in &scan.results {
        *by_outcome
            .entry(site.outcome.label().to_owned())
            .or_default() += 1;
    }
    println!("{by_outcome:#?}");
    for site in &scan.results {
        println!(
            "{}\t{}\t{:?}",
            site.site,
            site.outcome.label(),
            site.outcome
        );
    }
    Ok(())
}
