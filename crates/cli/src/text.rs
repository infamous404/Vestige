//! The CLI's words, in French or English (Fluent messages in `vestige-i18n`, `cli-*` keys), and
//! the plain-text rendering of the report.

use vestige_i18n::{I18n, Locale};
use vestige_ipc::{IpcError, StorageProblem};
use vestige_report::Block;

use crate::Exit;
use crate::args::UsageError;

/// `fr`, `fr-CA`, `en` or `en-CA`.
pub(crate) fn locale_of(value: &str) -> Option<Locale> {
    match value {
        "fr" | "fr-CA" => Some(Locale::FrCa),
        "en" | "en-CA" => Some(Locale::EnCa),
        _ => None,
    }
}

pub(crate) struct Text {
    pub(crate) i18n: I18n,
}

impl Text {
    /// `None` only if neither bundled language loads (the language tests prevent that).
    pub(crate) fn new(locale: Locale) -> Option<Self> {
        let i18n = I18n::new(locale)
            .or_else(|_| I18n::new(Locale::EnCa))
            .ok()?;
        Some(Self { i18n })
    }

    pub(crate) fn t(&self, id: &str) -> String {
        self.i18n.text(id, None)
    }

    pub(crate) fn with(&self, id: &str, args: &[(&'static str, String)]) -> String {
        self.i18n.text_with_strings(id, args)
    }

    pub(crate) fn usage_error(&self, err: UsageError) -> String {
        match err {
            UsageError::NoCommand => self.t("cli-error-no-command"),
            UsageError::UnknownCommand => self.t("cli-error-unknown-command"),
            UsageError::UnknownOption => self.t("cli-error-unknown-option"),
            UsageError::MissingValue(flag) => {
                self.with("cli-error-missing-value", &[("flag", flag.to_owned())])
            }
            UsageError::BadValue(flag) => {
                self.with("cli-error-bad-value", &[("flag", flag.to_owned())])
            }
            UsageError::NotForCommand(flag, command) => self.with(
                "cli-error-not-for-command",
                &[("flag", flag.to_owned()), ("command", command.to_owned())],
            ),
            UsageError::MissingNumber => self.t("cli-error-missing-number"),
            UsageError::UnexpectedArgument => self.t("cli-error-unexpected-argument"),
        }
    }

    /// The message and exit code for an error from the shared session code.
    pub(crate) fn ipc_error(&self, err: IpcError) -> (String, Exit) {
        match err {
            IpcError::ConsentRequired => (self.t("cli-consent-required"), Exit::Storage),
            IpcError::NoticeRequired => (self.t("cli-notice-required"), Exit::Storage),
            IpcError::NoEmails => (self.t("cli-no-emails"), Exit::Usage),
            IpcError::NoUsernames => (self.t("cli-no-usernames"), Exit::Usage),
            IpcError::Offline => (self.t("cli-offline"), Exit::Incomplete),
            IpcError::NoResults => (self.t("cli-no-results"), Exit::Incomplete),
            IpcError::InvalidEmail
            | IpcError::InvalidUsername
            | IpcError::AlreadyAdded
            | IpcError::ProfileFull => (self.t(err.message_id()), Exit::Usage),
            IpcError::Storage => (self.t("error-storage"), Exit::Storage),
            other => (self.t(other.message_id()), Exit::Internal),
        }
    }

    pub(crate) fn storage_problem(&self, problem: StorageProblem) -> String {
        let id = match problem {
            StorageProblem::KeyMissing => "storage-error-key-missing",
            StorageProblem::WrongKey => "storage-error-wrong-key",
            StorageProblem::Keychain => "storage-error-keychain",
            StorageProblem::TooNew => "storage-error-too-new",
            StorageProblem::InUse => "cli-storage-in-use",
            _ => "storage-error-other",
        };
        // Windows Credential Manager or the Secret Service on Linux, like the app.
        let id = vestige_ipc::Keychain::current().message_id(id);
        format!("{} {}", self.t(id), self.t("storage-error-help"))
    }

    /// `vestige help`: commands and options. Names stay as typed; descriptions are translated.
    pub(crate) fn help(&self) -> String {
        let rows = |items: &[(&str, &str)]| {
            items
                .iter()
                .map(|(name, id)| format!("  {name:<34} {}\n", self.t(id)))
                .collect::<String>()
        };
        let mut out = format!(
            "{}\n\n{}\n  vestige <command> [options]\n\n{}\n",
            self.t("cli-help-intro"),
            self.t("cli-help-usage"),
            self.t("cli-help-commands")
        );
        out.push_str(&rows(&[
            ("status", "cli-help-status"),
            ("profile", "cli-help-profile"),
            ("profile add-email", "cli-help-profile-add-email"),
            ("profile add-username", "cli-help-profile-add-username"),
            ("profile add-phone", "cli-help-profile-add-phone"),
            ("profile remove-email <n>", "cli-help-profile-remove-email"),
            (
                "profile remove-username <n>",
                "cli-help-profile-remove-username",
            ),
            ("profile remove-phone <n>", "cli-help-profile-remove-phone"),
            ("consent", "cli-help-consent"),
            ("check", "cli-help-check"),
            ("report", "cli-help-report"),
            ("plan", "cli-help-plan"),
            ("connections", "cli-help-connections"),
            ("generate", "cli-help-generate"),
            ("help, --help, -h", "cli-help-help"),
            ("--version, -V", "cli-help-version"),
        ]));
        out.push_str(&format!("\n{}\n", self.t("cli-help-options")));
        out.push_str(&rows(&[
            ("--lang fr|en", "cli-help-opt-lang"),
            ("--quiet", "cli-help-opt-quiet"),
            ("--full", "cli-help-opt-full"),
            ("--json", "cli-help-opt-json"),
            ("--output <file> [--force]", "cli-help-opt-output"),
            ("--fail-on low|medium|high", "cli-help-opt-fail-on"),
            ("--offline", "cli-help-opt-offline"),
            ("--password-stdin", "cli-help-opt-password-stdin"),
            ("--usernames [--accept-notice]", "cli-help-opt-usernames"),
            ("--length <8-128>", "cli-help-opt-length"),
            ("--no-upper --no-digits --no-symbols", "cli-help-opt-kinds"),
            ("--avoid-look-alikes", "cli-help-opt-look-alikes"),
        ]));
        out.push_str(&format!("\n{}\n", self.t("cli-help-exit")));
        out.push_str(&rows(&[
            ("0", "cli-help-exit-0"),
            ("1", "cli-help-exit-1"),
            ("2", "cli-help-exit-2"),
            ("3", "cli-help-exit-3"),
            ("4", "cli-help-exit-4"),
            ("5", "cli-help-exit-5"),
        ]));
        out.push_str(&format!("\n{}\n", self.t("cli-help-privacy")));
        out
    }

    /// The report's blocks as plain text. In a terminal, the file warning is replaced by the
    /// CLI's own warning (masked or full) and the file footer is left out.
    pub(crate) fn render(&self, blocks: &[Block], full: bool, for_file: bool) -> String {
        let mut out = String::new();
        let last = blocks.len().saturating_sub(1);
        for (i, block) in blocks.iter().enumerate() {
            match block {
                Block::Title(text) => {
                    out.push_str(text);
                    out.push('\n');
                }
                Block::Meta(text) if !for_file && i == last => {
                    // The footer speaks of a file.
                    let _ = text;
                }
                Block::Meta(text) => {
                    out.push_str(text);
                    out.push('\n');
                }
                Block::Warning(text) => {
                    let text = if for_file {
                        text.clone()
                    } else if full {
                        self.t("cli-full-warning")
                    } else {
                        self.t("cli-masked-note")
                    };
                    out.push_str(&format!("! {text}\n"));
                }
                Block::Heading(text) => {
                    out.push_str(&format!("\n{text}\n{}\n", "-".repeat(text.chars().count())));
                }
                Block::Subheading(text) => {
                    out.push_str(&format!("\n{text}\n"));
                }
                Block::Paragraph(text) => {
                    out.push_str(text);
                    out.push('\n');
                }
                Block::Bullet(text) => {
                    out.push_str(&format!("  - {text}\n"));
                }
                Block::Score { score, level } => {
                    out.push_str(&format!("{score} / 100  ({level})\n"));
                }
            }
        }
        out
    }
}
