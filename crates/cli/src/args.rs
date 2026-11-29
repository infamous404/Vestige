//! Command-line parsing, std only. Errors never repeat what the user typed (a mistyped command
//! or value could be an email address): they name a fixed flag or command at most.

use std::path::PathBuf;

use vestige_core::scoring::Level;
use vestige_i18n::Locale;

/// What to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Status,
    Profile(ProfileAction),
    Consent,
    Check,
    Report,
    Plan,
    Connections,
    Generate,
}

impl Command {
    /// The command's name as typed (fixed, never user text).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Help => "help",
            Self::Version => "--version",
            Self::Status => "status",
            Self::Profile(_) => "profile",
            Self::Consent => "consent",
            Self::Check => "check",
            Self::Report => "report",
            Self::Plan => "plan",
            Self::Connections => "connections",
            Self::Generate => "generate",
        }
    }
}

/// `vestige profile ...`. Values (addresses, usernames) are read from standard input, never
/// from the command line, so they stay out of shell history and process lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileAction {
    Show,
    AddEmail,
    AddUsername,
    AddPhone,
    /// 1-based number as listed by `vestige profile`.
    RemoveEmail(usize),
    RemoveUsername(usize),
    RemovePhone(usize),
}

/// Flags. Each command accepts only some of them (see [`allowed`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub lang: Option<Locale>,
    pub quiet: bool,
    pub offline: bool,
    pub json: bool,
    pub full: bool,
    pub force: bool,
    pub fail_on: Option<Level>,
    pub output: Option<PathBuf>,
    pub password_stdin: bool,
    pub usernames: bool,
    pub accept_notice: bool,
    pub length: Option<u8>,
    pub no_upper: bool,
    pub no_digits: bool,
    pub no_symbols: bool,
    pub avoid_look_alikes: bool,
}

/// A command line that cannot be run. Holds fixed names only, never user text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageError {
    NoCommand,
    UnknownCommand,
    UnknownOption,
    /// The flag needs a value (`--lang fr`).
    MissingValue(&'static str),
    BadValue(&'static str),
    /// The flag exists but not for this command.
    NotForCommand(&'static str, &'static str),
    /// `profile remove-email` needs a number.
    MissingNumber,
    /// Something extra on the command line (values are read from standard input).
    UnexpectedArgument,
}

/// Flags that take a value.
const VALUE_FLAGS: [&str; 4] = ["--lang", "--fail-on", "--output", "--length"];

/// Every flag, by name.
const ALL_FLAGS: [&str; 16] = [
    "--lang",
    "--quiet",
    "--offline",
    "--json",
    "--full",
    "--force",
    "--fail-on",
    "--output",
    "--password-stdin",
    "--usernames",
    "--accept-notice",
    "--length",
    "--no-upper",
    "--no-digits",
    "--no-symbols",
    "--avoid-look-alikes",
];

/// Flags a command accepts, besides `--lang` and `--quiet` (accepted everywhere).
fn allowed(command: Command) -> &'static [&'static str] {
    match command {
        Command::Check => &[
            "--offline",
            "--json",
            "--full",
            "--fail-on",
            "--output",
            "--force",
            "--password-stdin",
            "--usernames",
            "--accept-notice",
        ],
        Command::Report => &["--json", "--full", "--fail-on", "--output", "--force"],
        Command::Connections => &["--json", "--full", "--output", "--force"],
        Command::Profile(ProfileAction::Show) => &["--full"],
        Command::Generate => &[
            "--length",
            "--no-upper",
            "--no-digits",
            "--no-symbols",
            "--avoid-look-alikes",
        ],
        _ => &[],
    }
}

fn number(word: Option<&String>) -> Result<usize, UsageError> {
    word.and_then(|w| w.parse::<usize>().ok())
        .filter(|n| *n >= 1)
        .ok_or(UsageError::MissingNumber)
}

/// Parses `args` (without the program name).
pub fn parse(args: &[String]) -> Result<(Command, Options), UsageError> {
    let mut words = Vec::new();
    let mut flags: Vec<(&'static str, Option<String>)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        i += 1;
        if arg == "-h" {
            flags.push(("--help", None));
            continue;
        }
        if arg == "-V" {
            flags.push(("--version", None));
            continue;
        }
        if !arg.starts_with("--") {
            words.push(arg.clone());
            continue;
        }
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (arg.as_str(), None),
        };
        if name == "--help" || name == "--version" {
            flags.push((
                if name == "--help" {
                    "--help"
                } else {
                    "--version"
                },
                None,
            ));
            continue;
        }
        let flag = *ALL_FLAGS
            .iter()
            .find(|f| **f == name)
            .ok_or(UsageError::UnknownOption)?;
        let value = if VALUE_FLAGS.contains(&flag) {
            match inline {
                Some(value) => Some(value),
                None => {
                    let value = args.get(i).cloned().ok_or(UsageError::MissingValue(flag))?;
                    i += 1;
                    Some(value)
                }
            }
        } else if inline.is_some() {
            return Err(UsageError::BadValue(flag));
        } else {
            None
        };
        flags.push((flag, value));
    }

    let wants_help = flags.iter().any(|(f, _)| *f == "--help");
    let wants_version = flags.iter().any(|(f, _)| *f == "--version");
    let mut words = words.iter();
    let command = match words.next().map(String::as_str) {
        _ if wants_help => Command::Help,
        _ if wants_version => Command::Version,
        None => return Err(UsageError::NoCommand),
        Some("help") => Command::Help,
        Some("status") => Command::Status,
        Some("consent") => Command::Consent,
        Some("check") => Command::Check,
        Some("report") => Command::Report,
        Some("plan") => Command::Plan,
        Some("connections") => Command::Connections,
        Some("generate") => Command::Generate,
        Some("profile") => Command::Profile(match words.next().map(String::as_str) {
            None => ProfileAction::Show,
            Some("add-email") => ProfileAction::AddEmail,
            Some("add-username") => ProfileAction::AddUsername,
            Some("add-phone") => ProfileAction::AddPhone,
            Some("remove-phone") => ProfileAction::RemovePhone(number(words.next())?),
            Some("remove-email") => ProfileAction::RemoveEmail(number(words.next())?),
            Some("remove-username") => ProfileAction::RemoveUsername(number(words.next())?),
            Some(_) => return Err(UsageError::UnknownCommand),
        }),
        Some(_) => return Err(UsageError::UnknownCommand),
    };
    if !matches!(command, Command::Help | Command::Version) && words.next().is_some() {
        return Err(UsageError::UnexpectedArgument);
    }

    let mut options = Options::default();
    for (flag, value) in flags {
        if matches!(flag, "--help" | "--version") {
            continue;
        }
        if !matches!(flag, "--lang" | "--quiet") && !allowed(command).contains(&flag) {
            if matches!(command, Command::Help | Command::Version) {
                continue;
            }
            return Err(UsageError::NotForCommand(flag, command.name()));
        }
        let value = value.unwrap_or_default();
        match flag {
            "--lang" => {
                options.lang = Some(match value.as_str() {
                    "fr" | "fr-CA" => Locale::FrCa,
                    "en" | "en-CA" => Locale::EnCa,
                    _ => return Err(UsageError::BadValue(flag)),
                });
            }
            "--fail-on" => {
                options.fail_on = Some(match value.as_str() {
                    "low" => Level::Low,
                    "medium" => Level::Medium,
                    "high" => Level::High,
                    _ => return Err(UsageError::BadValue(flag)),
                });
            }
            "--output" => {
                if value.is_empty() {
                    return Err(UsageError::BadValue(flag));
                }
                options.output = Some(PathBuf::from(value));
            }
            "--length" => {
                options.length = Some(
                    value
                        .parse::<u8>()
                        .ok()
                        .filter(|n| {
                            (vestige_core::generator::MIN_LENGTH
                                ..=vestige_core::generator::MAX_LENGTH)
                                .contains(n)
                        })
                        .ok_or(UsageError::BadValue(flag))?,
                );
            }
            "--quiet" => options.quiet = true,
            "--offline" => options.offline = true,
            "--json" => options.json = true,
            "--full" => options.full = true,
            "--force" => options.force = true,
            "--password-stdin" => options.password_stdin = true,
            "--usernames" => options.usernames = true,
            "--accept-notice" => options.accept_notice = true,
            "--no-upper" => options.no_upper = true,
            "--no-digits" => options.no_digits = true,
            "--no-symbols" => options.no_symbols = true,
            "--avoid-look-alikes" => options.avoid_look_alikes = true,
            _ => return Err(UsageError::UnknownOption),
        }
    }
    if options.force && options.output.is_none() {
        return Err(UsageError::NotForCommand("--force", command.name()));
    }
    Ok((command, options))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn p(line: &str) -> Result<(Command, Options), UsageError> {
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        parse(&args)
    }

    #[test]
    fn commands_and_their_flags() {
        assert_eq!(p("status").unwrap().0, Command::Status);
        assert_eq!(p("help").unwrap().0, Command::Help);
        assert_eq!(p("--help").unwrap().0, Command::Help);
        assert_eq!(p("-h").unwrap().0, Command::Help);
        assert_eq!(p("report -h").unwrap().0, Command::Help);
        assert_eq!(p("--version").unwrap().0, Command::Version);
        assert_eq!(p("-V").unwrap().0, Command::Version);
        let (cmd, opts) = p("check --usernames --password-stdin --fail-on high --lang fr").unwrap();
        assert_eq!(cmd, Command::Check);
        assert!(opts.usernames && opts.password_stdin);
        assert_eq!(opts.fail_on, Some(Level::High));
        assert_eq!(opts.lang, Some(Locale::FrCa));
        let (_, opts) = p("report --json --output=out.json --force").unwrap();
        assert!(opts.json && opts.force);
        assert_eq!(opts.output, Some(PathBuf::from("out.json")));
        let (_, opts) = p("generate --length 32 --no-symbols").unwrap();
        assert_eq!(opts.length, Some(32));
        assert!(opts.no_symbols);
    }

    #[test]
    fn profile_actions() {
        assert_eq!(
            p("profile").unwrap().0,
            Command::Profile(ProfileAction::Show)
        );
        assert_eq!(
            p("profile add-email").unwrap().0,
            Command::Profile(ProfileAction::AddEmail)
        );
        assert_eq!(
            p("profile remove-email 2").unwrap().0,
            Command::Profile(ProfileAction::RemoveEmail(2))
        );
        assert_eq!(
            p("profile add-phone").unwrap().0,
            Command::Profile(ProfileAction::AddPhone)
        );
        assert_eq!(
            p("profile remove-phone 1").unwrap().0,
            Command::Profile(ProfileAction::RemovePhone(1))
        );
        assert_eq!(
            p("profile remove-username 1").unwrap().0,
            Command::Profile(ProfileAction::RemoveUsername(1))
        );
        assert_eq!(
            p("profile remove-email 0").unwrap_err(),
            UsageError::MissingNumber
        );
        assert_eq!(
            p("profile remove-email").unwrap_err(),
            UsageError::MissingNumber
        );
    }

    #[test]
    fn bad_lines_are_usage_errors() {
        assert_eq!(p("").unwrap_err(), UsageError::NoCommand);
        assert_eq!(p("scan").unwrap_err(), UsageError::UnknownCommand);
        assert_eq!(
            p("status --verbose").unwrap_err(),
            UsageError::UnknownOption
        );
        assert_eq!(
            p("check --lang").unwrap_err(),
            UsageError::MissingValue("--lang")
        );
        assert_eq!(
            p("check --lang de").unwrap_err(),
            UsageError::BadValue("--lang")
        );
        assert_eq!(
            p("report --fail-on extreme").unwrap_err(),
            UsageError::BadValue("--fail-on")
        );
        assert_eq!(
            p("generate --length 7").unwrap_err(),
            UsageError::BadValue("--length")
        );
        assert_eq!(
            p("generate --length 129").unwrap_err(),
            UsageError::BadValue("--length")
        );
        assert_eq!(
            p("plan --json").unwrap_err(),
            UsageError::NotForCommand("--json", "plan")
        );
        assert_eq!(
            p("report --force").unwrap_err(),
            UsageError::NotForCommand("--force", "report")
        );
        assert_eq!(
            p("--json=yes report").unwrap_err(),
            UsageError::BadValue("--json")
        );
    }

    #[test]
    fn values_never_come_from_the_command_line() {
        // An address typed as an argument is refused, and the error holds no user text.
        let err = p("profile add-email jane.doe@example.com").unwrap_err();
        assert_eq!(err, UsageError::UnexpectedArgument);
        assert!(!format!("{err:?}").contains("example.com"));
        let err = p("jane.doe@example.com").unwrap_err();
        assert!(!format!("{err:?}").contains("example.com"));
        let err = p("status --jane.doe@example.com").unwrap_err();
        assert!(!format!("{err:?}").contains("example.com"));
    }
}
