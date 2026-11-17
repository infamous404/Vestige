//! Manual smoke test against the LIVE provider APIs. Never run in CI.
//!
//! ```text
//! cargo run -p vestige-providers --example live_check -- you@your-domain.example
//! ```
//!
//! Then type a password to check and press Enter (or pipe one in). Only the first 5 hex
//! characters of its SHA-1 are sent. Leave the line empty to skip the password check.
//! Only use your own email address: Vestige is a self-check tool.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::io::BufRead;
use std::sync::Arc;

use secrecy::SecretString;
use vestige_core::EmailAddress;
use vestige_providers::cache::{CacheKeyer, MemoryCache};
use vestige_providers::http::{HttpConfig, OfflineSwitch, PoliteClient};
use vestige_providers::service::EmailBreachService;
use vestige_providers::sources::{PwnedPasswords, XposedOrNot};
use vestige_providers::traits::PasswordProvider;
use zeroize::Zeroize;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args()
        .nth(1)
        .ok_or("usage: live_check <your-own-email>")?;
    let email = EmailAddress::parse(&raw)?;

    let offline = OfflineSwitch::new(false);
    let client = Arc::new(PoliteClient::new(HttpConfig::default(), offline.clone())?);
    let service = EmailBreachService::new(
        vec![Arc::new(XposedOrNot::new(client.clone()))],
        Arc::new(MemoryCache::new()),
        Arc::new(CacheKeyer::random()?),
        offline,
    );

    println!("Checking {email} …");
    match service.lookup(&email, false).await {
        Ok(found) => {
            println!(
                "{} breach(es), data from {}",
                found.value.len(),
                found.provider
            );
            for b in &found.value {
                let date = b.date.map(|d| d.to_string()).unwrap_or_else(|| "?".into());
                let classes: Vec<String> =
                    b.data_classes.iter().map(|c| format!("{c:?}")).collect();
                println!(
                    "  - {} ({date}) [{}] password storage: {:?}",
                    b.title,
                    classes.join(", "),
                    b.password_risk
                );
            }
        }
        Err(err) => eprintln!("email lookup failed: {err}"),
    }

    eprintln!("Password to check (empty line to skip):");
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    let password = SecretString::from(line.trim_end_matches(['\r', '\n']).to_owned());
    line.zeroize();
    if !secrecy::ExposeSecret::expose_secret(&password).is_empty() {
        let exposure = PwnedPasswords::new(client)
            .check_password(&password)
            .await?;
        if exposure.is_exposed() {
            println!(
                "Password seen {} times in breaches. Do not use it.",
                exposure.times_seen
            );
        } else {
            println!("Password not found in known breaches.");
        }
    }
    Ok(())
}
