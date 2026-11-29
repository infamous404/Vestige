//! The commands. Each opens the data like the app does (same folder rules, same lock, same
//! keychain), runs through `vestige-session`, and prints masked text unless `--full` is given.
//! Nothing personal is ever printed on standard error except the warning that `--full` is on.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

use secrecy::SecretString;
use vestige_core::connections::{Os, Tag, analyze_with};
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::generator::{GenerateError, GeneratorOptions, generate};
use vestige_core::ledger::Purpose;
use vestige_core::plan::build_plan;
use vestige_core::profile::mask_username;
use vestige_core::scan::{PasswordOutcome, ScanResult};
use vestige_i18n::Locale;
use vestige_ipc::IpcError;
use vestige_providers::cache::{CacheKeyer, RefKind};
use vestige_providers::http::{OfflineSwitch, PoliteClient};
use vestige_providers::ledger::Ledger;
use vestige_providers::profiles::{self, CheckControl, SiteList, UsernameInput};
use vestige_providers::sources::{PwnedPasswords, XposedOrNot};
use vestige_providers::traits::EmailBreachProvider;
use vestige_session::checks::{self, BreachCheckInput, with_db};
use vestige_session::profile as prof;
use vestige_session::store::{SharedStorage, cache_keyer, open_storage};
use vestige_session::{clock, datadir};
use vestige_storage::SettingKey;
use zeroize::Zeroize;

use crate::args::{Command, Options, ProfileAction};
use crate::text::Text;
use crate::{Context, Exit, Io, Place};

/// One open session: the data, the keys and the network clients' shared ledger.
struct Session {
    storage: SharedStorage,
    keyer: Option<Arc<CacheKeyer>>,
    offline: OfflineSwitch,
    ledger: Arc<Ledger>,
    t: Text,
}

fn say(out: &mut dyn Write, text: &str) {
    let _ = writeln!(out, "{text}");
}

/// `VESTIGE_LOG=debug|info|warn`: logs on standard error, same filter as the app (Vestige's
/// crates at that level, everything else at WARN). Off by default. Logs never hold personal
/// data either way.
fn init_logging() {
    use tracing::Level;
    use tracing_subscriber::filter::Targets;
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;
    let level = match std::env::var("VESTIGE_LOG").ok().as_deref() {
        Some("debug") => Level::DEBUG,
        Some("info") => Level::INFO,
        Some("warn") => Level::WARN,
        _ => return,
    };
    let _ = tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_writer(std::io::stderr),
        )
        .with(
            Targets::new()
                .with_target("vestige_session", level)
                .with_target("vestige_storage", level)
                .with_target("vestige_providers", level)
                .with_default(Level::WARN),
        )
        .try_init();
}

fn runtime() -> Option<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()
}

pub(crate) fn run(command: Command, options: &Options, io: &mut Io<'_>, ctx: &Context) -> Exit {
    init_logging();
    let early = options.lang.unwrap_or(Locale::EnCa);
    let Some(t) = Text::new(early) else {
        say(io.err, "vestige: messages unavailable");
        return Exit::Internal;
    };
    match command {
        Command::Help => {
            let _ = write!(io.out, "{}", t.help());
            return Exit::Ok;
        }
        Command::Version => {
            say(
                io.out,
                &t.with(
                    "cli-version",
                    &[("version", env!("CARGO_PKG_VERSION").to_owned())],
                ),
            );
            return Exit::Ok;
        }
        Command::Generate => return generate_password(options, io, &t),
        Command::Connections => return connections(options, io, ctx, &t),
        _ => {}
    }
    let session = match open(ctx, options, &t) {
        Ok(session) => session,
        Err((message, exit)) => {
            say(io.err, &message);
            return exit;
        }
    };
    let result = match command {
        Command::Status => status(&session, io),
        Command::Profile(action) => profile(&session, action, options, io),
        Command::Consent => consent(&session, io),
        Command::Check => check(&session, options, io, ctx),
        Command::Report => report(&session, options, io),
        Command::Plan => plan(&session, io),
        _ => Ok(Exit::Ok),
    };
    match result {
        Ok(exit) => exit,
        Err(err) => {
            let (message, exit) = session.t.ipc_error(err);
            say(io.err, &message);
            exit
        }
    }
}

/// Opens the data like the app does. The language is `--lang`, else the app's saved choice,
/// else English.
fn open(ctx: &Context, options: &Options, t: &Text) -> Result<Session, (String, Exit)> {
    let (dir, secrets) = match &ctx.place {
        Place::Open { dir, secrets } => (dir.clone(), Some(secrets.clone())),
        Place::Resolve => {
            let real = datadir::local_data_dir().ok_or_else(|| {
                (
                    t.storage_problem(vestige_ipc::StorageProblem::Other),
                    Exit::Storage,
                )
            })?;
            let location = datadir::resolve(
                &real,
                std::env::var_os(datadir::DATA_DIR_ENV).as_deref(),
                cfg!(debug_assertions),
            )
            .and_then(|location| datadir::prepare(&location).map(|()| location))
            .map_err(|err| (err.to_string(), Exit::Storage))?;
            let secrets = datadir::secret_store(location.mode).ok();
            (location.dir, secrets)
        }
    };
    let storage = open_storage(&dir, secrets.as_deref());
    if let Some(problem) = storage.problem {
        return Err((t.storage_problem(problem), Exit::Storage));
    }
    let (saved_locale, saved_offline) = storage.db.as_ref().map_or((None, false), |db| {
        (
            prof::read(db, SettingKey::Locale),
            prof::flag(db, SettingKey::OfflineMode),
        )
    });
    let locale = options
        .lang
        .or_else(|| saved_locale.as_deref().and_then(Locale::from_tag))
        .unwrap_or(Locale::EnCa);
    let t = Text::new(locale)
        .ok_or_else(|| ("vestige: messages unavailable".to_owned(), Exit::Internal))?;
    Ok(Session {
        keyer: cache_keyer(secrets.as_deref()).map(Arc::new),
        storage: Arc::new(std::sync::Mutex::new(storage)),
        offline: OfflineSwitch::new(saved_offline || options.offline),
        ledger: Arc::new(Ledger::default()),
        t,
    })
}

/// One line from standard input, without its line ending. The buffer is wiped.
fn read_line(stdin: &mut dyn BufRead) -> Option<String> {
    let mut line = String::new();
    let read = stdin.read_line(&mut line).ok()?;
    let value = line.trim_end_matches(['\r', '\n']).to_owned();
    line.zeroize();
    (read > 0 && !value.is_empty()).then_some(value)
}

fn numbered_email(t: &Text, n: usize, address: &str) -> String {
    t.with(
        "email-numbered",
        &[("n", n.to_string()), ("address", address.to_owned())],
    )
}

fn numbered_phone(t: &Text, n: usize, masked: &str) -> String {
    format!(
        "{} ({masked})",
        t.with("home-item-phone", &[("n", n.to_string())])
    )
}

fn numbered_username(t: &Text, n: usize, username: &str) -> String {
    t.with(
        "cli-username-numbered",
        &[("n", n.to_string()), ("username", username.to_owned())],
    )
}

fn full_warning(io: &mut Io<'_>, t: &Text) {
    say(io.err, &t.t("cli-full-warning"));
}

fn status(s: &Session, io: &mut Io<'_>) -> Result<Exit, IpcError> {
    let t = &s.t;
    let (profile, consent, latest) = with_db(&s.storage, |db| {
        Ok((
            prof::profile(db)?,
            prof::consent_current(db),
            checks::latest_for_profile(db, s.keyer.as_deref())?,
        ))
    })?;
    say(
        io.out,
        &t.with(
            "cli-status-profile",
            &[
                ("emails", profile.emails.len().to_string()),
                ("usernames", profile.usernames.len().to_string()),
            ],
        ),
    );
    say(
        io.out,
        &t.t(if consent {
            "cli-status-consent-yes"
        } else {
            "cli-status-consent-no"
        }),
    );
    say(
        io.out,
        &t.t(if s.offline.is_offline() {
            "cli-status-offline-on"
        } else {
            "cli-status-offline-off"
        }),
    );
    match latest {
        Some(result) => say(
            io.out,
            &t.with(
                "cli-status-last-check",
                &[
                    (
                        "date",
                        format!(
                            "{:04}-{:02}-{:02}",
                            result.as_of.year, result.as_of.month, result.as_of.day
                        ),
                    ),
                    ("score", result.report.score.to_string()),
                    ("level", level_text(t, &result)),
                ],
            ),
        ),
        None => say(io.out, &t.t("cli-status-never")),
    }
    Ok(Exit::Ok)
}

fn level_text(t: &Text, result: &ScanResult) -> String {
    use vestige_core::scoring::Level;
    t.t(match result.report.level {
        Level::Low => "level-badge-low",
        Level::Medium => "level-badge-medium",
        Level::High => "level-badge-high",
    })
}

fn profile(
    s: &Session,
    action: ProfileAction,
    options: &Options,
    io: &mut Io<'_>,
) -> Result<Exit, IpcError> {
    let t = &s.t;
    match action {
        ProfileAction::Show => {
            let (emails, usernames, phones) = with_db(&s.storage, |db| {
                let emails: Vec<String> = if options.full {
                    db.email_entries()
                        .map_err(prof::storage_err)?
                        .into_iter()
                        .map(|(_, e)| e)
                        .collect()
                } else {
                    prof::profile(db)?
                        .emails
                        .into_iter()
                        .map(|e| e.masked)
                        .collect()
                };
                let phones: Vec<String> = if options.full {
                    db.phone_entries()
                        .map_err(prof::storage_err)?
                        .into_iter()
                        .map(|(_, p, _)| p)
                        .collect()
                } else {
                    prof::profile(db)?
                        .phones
                        .into_iter()
                        .map(|p| p.masked)
                        .collect()
                };
                Ok((emails, db.usernames().map_err(prof::storage_err)?, phones))
            })?;
            if options.full {
                full_warning(io, t);
                say(io.out, &format!("! {}", t.t("cli-full-warning")));
            }
            if emails.is_empty() && usernames.is_empty() && phones.is_empty() {
                say(io.out, &t.t("cli-profile-empty"));
            }
            for (i, email) in emails.iter().enumerate() {
                say(io.out, &numbered_email(t, i + 1, email));
            }
            for (i, username) in usernames.iter().enumerate() {
                let shown = if options.full {
                    username.clone()
                } else {
                    mask_username(username)
                };
                say(io.out, &numbered_username(t, i + 1, &shown));
            }
            for (i, phone) in phones.iter().enumerate() {
                say(io.out, &numbered_phone(t, i + 1, phone));
            }
            Ok(Exit::Ok)
        }
        ProfileAction::AddPhone => {
            let Some(mut value) = read_line(io.stdin) else {
                say(io.err, &t.t("cli-stdin-empty"));
                return Ok(Exit::Usage);
            };
            let outcome = with_db(&s.storage, |db| prof::add_phone(db, &value));
            value.zeroize();
            let profile = outcome?;
            let masked = profile
                .phones
                .last()
                .map(|p| p.masked.clone())
                .unwrap_or_default();
            let line = numbered_phone(t, profile.phones.len(), &masked);
            say(io.out, &t.with("cli-added", &[("item", line)]));
            Ok(Exit::Ok)
        }
        ProfileAction::RemovePhone(n) => {
            let profile = with_db(&s.storage, prof::profile)?;
            let Some(entry) = profile.phones.get(n - 1) else {
                say(io.err, &t.t("cli-error-no-such-number"));
                return Ok(Exit::Usage);
            };
            with_db(&s.storage, |db| prof::remove_phone(db, entry.id))?;
            say(
                io.out,
                &t.with(
                    "cli-removed",
                    &[("item", numbered_phone(t, n, &entry.masked))],
                ),
            );
            Ok(Exit::Ok)
        }
        ProfileAction::AddEmail | ProfileAction::AddUsername => {
            let Some(mut value) = read_line(io.stdin) else {
                say(io.err, &t.t("cli-stdin-empty"));
                return Ok(Exit::Usage);
            };
            let outcome = with_db(&s.storage, |db| {
                if action == ProfileAction::AddEmail {
                    prof::add_email(db, &value)
                } else {
                    prof::add_username(db, &value)
                }
            });
            value.zeroize();
            let profile = outcome?;
            let line = if action == ProfileAction::AddEmail {
                let n = profile.emails.len();
                let masked = profile
                    .emails
                    .last()
                    .map(|e| e.masked.clone())
                    .unwrap_or_default();
                numbered_email(t, n, &masked)
            } else {
                let n = profile.usernames.len();
                let masked = profile
                    .usernames
                    .last()
                    .map(|u| mask_username(u))
                    .unwrap_or_default();
                numbered_username(t, n, &masked)
            };
            say(io.out, &t.with("cli-added", &[("item", line)]));
            Ok(Exit::Ok)
        }
        ProfileAction::RemoveEmail(n) => {
            let profile = with_db(&s.storage, prof::profile)?;
            let Some(entry) = profile.emails.get(n - 1) else {
                say(io.err, &t.t("cli-error-no-such-number"));
                return Ok(Exit::Usage);
            };
            let Some(rt) = runtime() else {
                return Err(IpcError::Internal);
            };
            rt.block_on(checks::remove_email(
                &s.storage,
                s.keyer.clone(),
                &s.offline,
                entry.id,
            ))?;
            say(
                io.out,
                &t.with(
                    "cli-removed",
                    &[("item", numbered_email(t, n, &entry.masked))],
                ),
            );
            Ok(Exit::Ok)
        }
        ProfileAction::RemoveUsername(n) => {
            let usernames = with_db(&s.storage, |db| db.usernames().map_err(prof::storage_err))?;
            let Some(username) = usernames.get(n - 1) else {
                say(io.err, &t.t("cli-error-no-such-number"));
                return Ok(Exit::Usage);
            };
            with_db(&s.storage, |db| prof::remove_username(db, username))?;
            say(
                io.out,
                &t.with(
                    "cli-removed",
                    &[("item", numbered_username(t, n, &mask_username(username)))],
                ),
            );
            Ok(Exit::Ok)
        }
    }
}

/// `vestige consent`: the same disclaimer as the app's first screen; typing `yes` (or `oui`)
/// records it.
fn consent(s: &Session, io: &mut Io<'_>) -> Result<Exit, IpcError> {
    let t = &s.t;
    for id in [
        "consent-title",
        "consent-intro",
        "consent-own-only",
        "consent-local",
        "consent-checkbox",
    ] {
        say(io.out, &t.t(id));
    }
    let _ = write!(io.err, "{} ", t.t("cli-consent-prompt"));
    let _ = io.err.flush();
    let answer = read_line(io.stdin).unwrap_or_default();
    if matches!(answer.trim().to_lowercase().as_str(), "yes" | "oui") {
        with_db(&s.storage, prof::accept_consent)?;
        say(io.out, &t.t("cli-consent-done"));
        Ok(Exit::Ok)
    } else {
        say(io.err, &t.t("cli-consent-declined"));
        Ok(Exit::Storage)
    }
}

/// Did any lookup not run (the result then rests partly on saved data, or on nothing)?
fn incomplete(result: &ScanResult) -> bool {
    result.emails.iter().any(|e| e.problem.is_some())
        || matches!(result.password, Some(PasswordOutcome::NotChecked { .. }))
        || result
            .profiles
            .as_ref()
            .is_some_and(|p| p.stopped.is_some())
}

fn verdict(result: &ScanResult, options: &Options, extra_incomplete: bool) -> Exit {
    if options
        .fail_on
        .is_some_and(|level| result.report.level >= level)
    {
        Exit::FailOn
    } else if extra_incomplete || incomplete(result) {
        Exit::Incomplete
    } else {
        Exit::Ok
    }
}

/// Writes `text` to `path`. An existing file is replaced only with `--force`.
fn write_file(path: &Path, text: &str, force: bool) -> std::io::Result<()> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if force {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    let mut file = open.open(path)?;
    file.write_all(text.as_bytes())?;
    file.flush()
}

/// Prints (or writes) `text`. Returns `false` if the file could not be written.
fn emit(text: &str, options: &Options, io: &mut Io<'_>, t: &Text) -> Option<Exit> {
    match &options.output {
        None => {
            let _ = write!(io.out, "{text}");
            None
        }
        Some(path) => match write_file(path, text, options.force) {
            Ok(()) => {
                say(
                    io.err,
                    &t.with("cli-written", &[("file", path.display().to_string())]),
                );
                None
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                say(io.err, &t.t("cli-file-exists"));
                Some(Exit::Usage)
            }
            Err(_) => {
                say(io.err, &t.t("cli-file-failed"));
                Some(Exit::Internal)
            }
        },
    }
}

/// The report for `result`: text (the same blocks as the PDF) or JSON (the app's export).
fn emit_report(
    s: &Session,
    result: &ScanResult,
    options: &Options,
    io: &mut Io<'_>,
    extra_incomplete: bool,
) -> Result<Exit, IpcError> {
    let t = &s.t;
    let cards = vestige_remediation::load_all().unwrap_or_default();
    let plan = build_plan(result, &cards);
    let (resolved, full_emails, phones) = with_db(&s.storage, |db| {
        let resolved: BTreeSet<String> = db
            .resolved_steps()
            .map_err(prof::storage_err)?
            .into_iter()
            .collect();
        let full = match (&s.keyer, options.full) {
            (Some(keyer), true) => prof::full_emails(db, keyer)?,
            _ => Vec::new(),
        };
        // Phone facts are worked out offline from the saved numbers (none in a demo report).
        let phones = if result.demo {
            Vec::new()
        } else {
            prof::phone_results(db)?
                .into_iter()
                .map(|r| r.facts)
                .collect()
        };
        Ok((resolved, full, phones))
    })?;
    if options.full {
        full_warning(io, t);
    }
    let text = if options.json {
        let json = vestige_report::json::JsonOptions {
            full_details: options.full,
            resolved,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            exported_on: Some(clock::today()),
            phones,
        };
        let mut text = vestige_report::json::export_text(result, &plan.steps, &json);
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text
    } else {
        let blocks = vestige_report::build(
            result,
            &plan.steps,
            &t.i18n,
            &vestige_report::ReportOptions {
                full_details: options.full,
                full_emails,
                phones,
            },
        );
        let mut text = t.render(&blocks, options.full, options.output.is_some());
        if incomplete(result) || extra_incomplete {
            text.push_str(&format!("\n! {}\n", t.t("cli-incomplete")));
        }
        text
    };
    if let Some(exit) = emit(&text, options, io, t) {
        return Ok(exit);
    }
    Ok(verdict(result, options, extra_incomplete))
}

fn report(s: &Session, options: &Options, io: &mut Io<'_>) -> Result<Exit, IpcError> {
    let latest = with_db(&s.storage, |db| {
        checks::latest_for_profile(db, s.keyer.as_deref())
    })?;
    match latest {
        Some(result) => emit_report(s, &result, options, io, false),
        None => Err(IpcError::NoResults),
    }
}

fn plan(s: &Session, io: &mut Io<'_>) -> Result<Exit, IpcError> {
    let t = &s.t;
    let (latest, resolved) = with_db(&s.storage, |db| {
        Ok((
            checks::latest_for_profile(db, s.keyer.as_deref())?,
            db.resolved_steps().map_err(prof::storage_err)?,
        ))
    })?;
    let Some(result) = latest else {
        return Err(IpcError::NoResults);
    };
    let cards = vestige_remediation::load_all().unwrap_or_default();
    let steps = build_plan(&result, &cards).steps;
    if steps.is_empty() {
        say(io.out, &t.t("cli-plan-empty"));
    }
    for (i, step) in steps.iter().enumerate() {
        let (title, body) = t.i18n.plan_step(step);
        let mark = if resolved.contains(&step.key) {
            format!(" [{}]", t.t("cli-plan-resolved"))
        } else {
            String::new()
        };
        say(io.out, &format!("{}. {title}{mark}", i + 1));
        say(io.out, &format!("   {body}"));
    }
    Ok(Exit::Ok)
}

/// What was sent, by host and purpose (like the Network ledger), on standard error.
fn requests(s: &Session, options: &Options, io: &mut Io<'_>) {
    if options.quiet {
        return;
    }
    let t = &s.t;
    let (entries, _) = s.ledger.snapshot();
    if entries.is_empty() {
        say(io.err, &t.t("cli-requests-none"));
        return;
    }
    let mut groups: BTreeMap<(String, &'static str), u32> = BTreeMap::new();
    for entry in &entries {
        let purpose = match entry.purpose {
            Purpose::BreachLookup => "ledger-purpose-breach",
            Purpose::PasswordCheck => "ledger-purpose-password",
            Purpose::UsernameCheck => "ledger-purpose-username",
        };
        *groups.entry((entry.host.clone(), purpose)).or_default() += 1;
    }
    say(
        io.err,
        &t.with(
            "cli-requests-title",
            &[("count", entries.len().to_string())],
        ),
    );
    if groups.len() > 12 {
        // A username check asks hundreds of sites: a count per purpose is enough here.
        let mut by_purpose: BTreeMap<&'static str, (u32, u32)> = BTreeMap::new();
        for ((_, purpose), n) in &groups {
            let e = by_purpose.entry(purpose).or_default();
            e.0 += 1;
            e.1 += n;
        }
        for (purpose, (hosts, n)) in by_purpose {
            say(
                io.err,
                &t.with(
                    "cli-requests-purpose",
                    &[
                        ("purpose", t.t(purpose)),
                        ("hosts", hosts.to_string()),
                        ("count", n.to_string()),
                    ],
                ),
            );
        }
    } else {
        for ((host, purpose), n) in groups {
            say(io.err, &format!("  {host}: {n} ({})", t.t(purpose)));
        }
    }
}

fn check(s: &Session, options: &Options, io: &mut Io<'_>, ctx: &Context) -> Result<Exit, IpcError> {
    let t = &s.t;
    let (consent, notice, host_sites, emails, usernames) = with_db(&s.storage, |db| {
        Ok((
            prof::consent_current(db),
            prof::notice_accepted(db),
            prof::flag(db, SettingKey::UsernameHostSites),
            prof::parse_emails(&db.emails().map_err(prof::storage_err)?),
            db.usernames().map_err(prof::storage_err)?,
        ))
    })?;
    if !consent {
        return Err(IpcError::ConsentRequired);
    }
    if emails.is_empty() && !options.usernames {
        return Err(IpcError::NoEmails);
    }
    if options.usernames {
        if usernames.is_empty() {
            return Err(IpcError::NoUsernames);
        }
        if !notice {
            let sites = ctx
                .wiring
                .sites
                .as_ref()
                .map_or(0, |(list, _)| list.sites.len());
            let sites = if sites == 0 {
                SiteList::bundled()
                    .map(|l| l.without_username_in_host().sites.len())
                    .unwrap_or(0)
            } else {
                sites
            };
            say(io.err, &t.t("notice-title"));
            say(
                io.err,
                &t.with("notice-body", &[("sites", sites.to_string())]),
            );
            say(io.err, &t.t("notice-body-2"));
            if !options.accept_notice {
                return Err(IpcError::NoticeRequired);
            }
            with_db(&s.storage, prof::accept_notice)?;
        }
    }
    let keyer = s.keyer.clone().ok_or(IpcError::Internal)?;
    let password = if options.password_stdin {
        match read_line(io.stdin) {
            Some(mut line) => {
                let secret = SecretString::from(line.clone());
                line.zeroize();
                Some(secret)
            }
            None => {
                say(io.err, &t.t("cli-stdin-empty"));
                return Ok(Exit::Usage);
            }
        }
    } else {
        None
    };
    let rt = runtime().ok_or(IpcError::Internal)?;
    let new_client = |config| {
        PoliteClient::new(config, s.offline.clone())
            .map(|c| Arc::new(c.with_ledger(s.ledger.clone())))
            .map_err(|_| IpcError::Internal)
    };
    let mut latest: Option<ScanResult> = None;
    if !emails.is_empty() {
        if !options.quiet {
            say(
                io.err,
                &t.with("cli-check-running", &[("count", emails.len().to_string())]),
            );
        }
        let client = new_client(ctx.wiring.lookup.clone())?;
        let xposedornot: Arc<dyn EmailBreachProvider> = Arc::new(match &ctx.wiring.xposedornot {
            Some(url) => XposedOrNot::with_base_url(client.clone(), url.clone()),
            None => XposedOrNot::new(client.clone()),
        });
        let pwned = match &ctx.wiring.pwned_passwords {
            Some(url) => PwnedPasswords::with_base_url(client, url.clone()),
            None => PwnedPasswords::new(client),
        };
        let outcome = rt.block_on(checks::exposure_check(
            &s.storage,
            BreachCheckInput {
                providers: vec![xposedornot],
                passwords: &pwned,
                keyer: keyer.clone(),
                offline: s.offline.clone(),
                password: password.as_ref(),
            },
        ));
        drop(password);
        latest = Some(outcome?);
    }
    let mut skipped_usernames = false;
    if options.usernames {
        if s.offline.is_offline() {
            say(io.err, &t.t("cli-offline"));
            skipped_usernames = true;
        } else {
            // Like the app: no site that puts the username in its host name unless the user
            // turned that on in the app's Settings.
            let (list, config) = match &ctx.wiring.sites {
                Some((list, config)) => (list.clone(), config.clone()),
                None => {
                    let full = SiteList::bundled().map_err(|_| IpcError::Internal)?;
                    let list = if host_sites {
                        full
                    } else {
                        full.without_username_in_host()
                    };
                    let config = profiles::http_config(&list);
                    (list, config)
                }
            };
            let client = new_client(config)?;
            if !options.quiet {
                say(
                    io.err,
                    &t.with(
                        "cli-check-usernames-running",
                        &[
                            ("count", usernames.len().to_string()),
                            ("sites", list.sites.len().to_string()),
                        ],
                    ),
                );
            }
            let users: Vec<UsernameInput> = usernames
                .iter()
                .map(|u| UsernameInput {
                    username: u.clone(),
                    user_ref: keyer.subject_ref(RefKind::Username, u),
                })
                .collect();
            let keys = prof::email_keys(&keyer, &emails);
            let now = u64::try_from(clock::now_unix()).unwrap_or(0);
            let scan = rt.block_on(profiles::check_usernames(
                &client,
                &list,
                &users,
                &CheckControl::new(),
                now,
            ));
            latest = Some(checks::save_username_check(&s.storage, &keys, scan)?);
        }
    }
    requests(s, options, io);
    match latest {
        Some(result) => emit_report(s, &result, options, io, skipped_usernames),
        None => Err(IpcError::Offline),
    }
}

/// `vestige connections`: a live snapshot (never saved). By default no address, port, process
/// number or folder is shown: counts and program names only. `--full` adds them.
fn connections(options: &Options, io: &mut Io<'_>, ctx: &Context, t: &Text) -> Exit {
    let Some(os) = vestige_connections::current_os() else {
        say(io.err, &t.t("error-connections"));
        return Exit::Internal;
    };
    let now = u64::try_from(clock::now_unix()).unwrap_or(0);
    let Ok(snapshot) = (ctx.wiring.connections)(now) else {
        say(io.err, &t.t("error-connections"));
        return Exit::Internal;
    };
    let list = vestige_connections::known::load().unwrap_or_default();
    let geo = vestige_connections::geo::Geo::bundled().ok();
    let locate = |ip| geo.as_ref().and_then(|g| g.locate(ip));
    let mut report = analyze_with(&snapshot, &list, false, &locate);
    if !options.full {
        for row in &mut report.rows {
            row.endpoints.clear();
            row.listening.clear();
            row.pids.clear();
            row.path = None;
        }
    } else {
        full_warning(io, t);
    }
    let text = if options.json {
        let value = serde_json::json!({
            "format": "vestige-connections",
            "version": 1,
            "full_details": options.full,
            "report": report,
        });
        let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
        text.push('\n');
        text
    } else {
        let mut text = String::new();
        if options.full {
            text.push_str(&format!("! {}\n", t.t("cli-full-warning")));
        }
        text.push_str(&t.i18n.explain(Subject::ConnectionsBrief(&report.overview)));
        text.push_str("\n\n");
        for row in &report.rows {
            let name = row
                .name
                .clone()
                .unwrap_or_else(|| t.t("conn-unidentified-name"));
            let tag = t.t(match row.tag {
                Tag::TakeALook => "conn-tag-take-a-look",
                Tag::NotOnList => "conn-tag-not-on-list",
                Tag::Unidentified => "conn-tag-unidentified",
                Tag::System if os == Os::Windows => "conn-tag-system-windows",
                Tag::System => "conn-tag-system-linux",
                Tag::Known => "conn-tag-known",
            });
            text.push_str(&t.with(
                "cli-conn-row",
                &[
                    ("name", name),
                    ("tag", tag),
                    ("internet", row.internet.to_string()),
                    ("local", row.local_network.to_string()),
                ],
            ));
            text.push('\n');
            if let Some(path) = &row.path {
                text.push_str(&format!("    {path}\n"));
            }
        }
        text.push_str(&format!("\n{}\n", t.t("conn-approximate")));
        text
    };
    emit(&text, options, io, t).unwrap_or(Exit::Ok)
}

/// `vestige generate`: a random password on standard output (nothing else there, so it can be
/// piped). Never saved, never logged, no clipboard.
fn generate_password(options: &Options, io: &mut Io<'_>, t: &Text) -> Exit {
    let defaults = GeneratorOptions::default();
    let generator = GeneratorOptions {
        length: options.length.unwrap_or(defaults.length),
        upper: !options.no_upper,
        digits: !options.no_digits,
        symbols: !options.no_symbols,
        avoid_look_alikes: options.avoid_look_alikes,
        ..defaults
    };
    match generate(&generator, &mut |buf| {
        getrandom::fill(buf).map_err(|_| GenerateError::Random)
    }) {
        Ok(password) => {
            let _ = writeln!(io.out, "{}", password.as_str());
            Exit::Ok
        }
        Err(_) => {
            say(io.err, &t.t("error-internal"));
            Exit::Internal
        }
    }
}
