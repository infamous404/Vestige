//! `vestige`: the command-line tool. The same self-check as the app, on the same profile and
//! data, scriptable: masked output by default, documented exit codes, JSON reports in the
//! app's export format, French and English.
//!
//! A thin shell over `vestige-session` and the other Vestige crates, like the app. It works only
//! on **your own profile** (at most 10 addresses and 10 usernames, typed through standard input):
//! no list of other people can be checked with it.

mod args;
mod commands;
mod text;

use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::Arc;

pub use args::{Command, Options, ProfileAction, UsageError, parse};
use vestige_providers::http::HttpConfig;
use vestige_providers::profiles::SiteList;
use vestige_storage::secrets::SecretStore;

/// Exit codes (documented in `docs/cli.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Exit {
    Ok = 0,
    /// Something unexpected failed.
    Internal = 1,
    /// The command line or an input value is not valid.
    Usage = 2,
    /// `--fail-on <level>`: the score is at or above that level.
    FailOn = 3,
    /// Some lookups could not run (offline, rate limited, service down), or nothing was checked
    /// yet. Never reported as clean.
    Incomplete = 4,
    /// Storage, keychain, consent or notice: the data cannot be opened (Vestige is open, the key
    /// is missing...), or the user has not agreed yet.
    Storage = 5,
}

/// Standard input, output and error, so tests can run the CLI in-process.
pub struct Io<'a> {
    pub stdin: &'a mut dyn BufRead,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
}

impl std::fmt::Debug for Io<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Io")
    }
}

/// Where the data is.
pub enum Place {
    /// Like the app: the real folder in release builds, the development folder in development
    /// builds, or the throwaway folder named by `VESTIGE_DATA_DIR` (see
    /// `vestige_session::datadir`).
    Resolve,
    /// An already prepared folder and its keys (tests).
    Open {
        dir: PathBuf,
        secrets: Arc<dyn SecretStore>,
    },
}

impl std::fmt::Debug for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Resolve => "Place::Resolve",
            Self::Open { .. } => "Place::Open",
        })
    }
}

/// Takes a connection snapshot at the given Unix time.
pub type ConnectionSource = Arc<
    dyn Fn(u64) -> Result<vestige_core::connections::Snapshot, vestige_connections::SnapshotError>
        + Send
        + Sync,
>;

/// What the CLI talks to. Production values everywhere except in tests (local mock server).
pub struct Wiring {
    /// Settings of the lookup client (breaches, password).
    pub lookup: HttpConfig,
    /// Base addresses of the lookup services; `None` means the real one.
    pub xposedornot: Option<url::Url>,
    pub pwned_passwords: Option<url::Url>,
    /// The username-check site list and its client settings; `None` means the bundled list.
    pub sites: Option<(SiteList, HttpConfig)>,
    pub connections: ConnectionSource,
}

impl Wiring {
    #[must_use]
    pub fn production() -> Self {
        Self {
            lookup: HttpConfig::default(),
            xposedornot: None,
            pwned_passwords: None,
            sites: None,
            connections: Arc::new(vestige_connections::snapshot),
        }
    }
}

impl std::fmt::Debug for Wiring {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wiring")
            .field("test_services", &self.xposedornot.is_some())
            .finish_non_exhaustive()
    }
}

/// Where the CLI runs.
#[derive(Debug)]
pub struct Context {
    pub place: Place,
    pub wiring: Wiring,
}

impl Context {
    #[must_use]
    pub fn production() -> Self {
        Self {
            place: Place::Resolve,
            wiring: Wiring::production(),
        }
    }
}

/// Runs one command line (without the program name).
pub fn run(args: &[String], io: &mut Io<'_>, ctx: &Context) -> Exit {
    match parse(args) {
        Ok((command, options)) => commands::run(command, &options, io, ctx),
        Err(err) => {
            let lang = args
                .windows(2)
                .find(|w| w[0] == "--lang")
                .and_then(|w| text::locale_of(&w[1]))
                .or_else(|| {
                    args.iter()
                        .find_map(|a| a.strip_prefix("--lang=").and_then(text::locale_of))
                });
            let Some(t) = text::Text::new(lang.unwrap_or(vestige_i18n::Locale::EnCa)) else {
                let _ = writeln!(io.err, "vestige: messages unavailable");
                return Exit::Internal;
            };
            let _ = writeln!(io.err, "{}", t.usage_error(err));
            let _ = writeln!(io.err, "{}", t.t("cli-hint-help"));
            Exit::Usage
        }
    }
}
