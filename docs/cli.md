# Vestige command-line tool (`vestige`)

*[Version française](cli.fr.md)*

The same self-check as the app, for scripts and terminals. It uses **your own profile** and the
same encrypted data as the app (same folder, same keychain entry), so the app and the CLI see
the same results. Built from `crates/cli` (`cargo build -p vestige-cli --release`); the binary
is `vestige`.

## Your own data only

- The CLI works on your profile only: at most 10 email addresses and 10 usernames. There is no
  way to give it a list of other people.
- Addresses and usernames are typed through **standard input**, never on the command line, so
  they stay out of shell history and process lists. A password to check is read the same way
  (`--password-stdin`).
- Before the first check, confirm that the data is yours: `vestige consent` (or accept in the
  app). Before the first username check, the CLI shows the same notice as the app ("each site
  will see a request") and needs `--accept-notice`.
- Close the app before using the CLI: only one of them can open the data at a time (exit 5).

## Commands

| Command | What it does | Sends anything? |
|---|---|---|
| `vestige status` | Profile counts, agreement, offline mode, last check and score | No |
| `vestige profile` | Your addresses and usernames, numbered and masked | No |
| `vestige profile add-email` | Adds the address read from standard input | No |
| `vestige profile add-username` | Adds the username read from standard input | No |
| `vestige profile remove-email <n>` | Removes address number `n` (and its saved lookup) | No |
| `vestige profile remove-username <n>` | Removes username number `n` | No |
| `vestige profile add-phone` | Adds the phone number read from standard input (without `+`, read as +1) | No |
| `vestige profile remove-phone <n>` | Removes phone number `n` | No |
| `vestige consent` | Shows the disclaimer; type `yes` (or `oui`) to agree | No |
| `vestige check` | Checks your exposure now and prints the report | Yes: the same services as the app |
| `vestige report` | The latest report | No |
| `vestige plan` | Your action plan, with steps marked resolved in the app | No |
| `vestige connections` | Which programs are connected (live snapshot, never saved) | No |
| `vestige generate` | A random password on standard output (never saved, no clipboard) | No |
| `vestige help`, `--help`, `-h` | Help | No |
| `vestige --version`, `-V` | Version | No |

## Options

| Option | For | Effect |
|---|---|---|
| `--lang fr\|en` | all | Language. Default: the app's choice, else English |
| `--quiet` | all | No progress or request summary on standard error |
| `--full` | `check`, `report`, `profile`, `connections` | Full addresses, usernames, profile addresses (and, for connections, folders and network addresses). Prints a warning in the output **and** on standard error |
| `--json` | `check`, `report`, `connections` | JSON output |
| `--output <file>` | `check`, `report`, `connections` | Write to a file. An existing file is never replaced unless `--force` is given |
| `--fail-on low\|medium\|high` | `check`, `report` | Exit 3 if the score is at or above that level |
| `--offline` | `check` | No lookup: saved results only (exit 4) |
| `--password-stdin` | `check` | Also check a password (first line of standard input). Only the first 5 characters of its SHA-1 leave the computer |
| `--usernames`, `--accept-notice` | `check` | Also check your usernames on public websites |
| `--length <8-128>`, `--no-upper`, `--no-digits`, `--no-symbols`, `--avoid-look-alikes` | `generate` | Password options |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Done |
| 1 | Unexpected error |
| 2 | Invalid command line or value (for example an invalid address, or a file that exists without `--force`) |
| 3 | `--fail-on`: the score is at or above that level |
| 4 | Incomplete: some lookups could not run (offline, rate limited, service down), or nothing was checked yet. Never reported as clean |
| 5 | Data unavailable (the app is open, the key is missing) or agreement needed (`consent`, `--accept-notice`) |

If both 3 and 4 apply, the CLI exits with 3.

## Output

- **Masked by default**: addresses as `Email 1 (j•••@e•••.com)`, usernames as `z•••`, no profile
  addresses. Error messages never repeat what you typed.
- **Text report**: the same content as the app's PDF report (score, summary, the points of each
  finding, what was checked, the action plan, data sources).
- **`report --json`**: exactly the app's JSON export (`vestige-export` v1), described in
  [export-format.md](export-format.md), schema in `schema/vestige-export-v1.schema.json`.
- **`connections --json`**: `{"format": "vestige-connections", "version": 1, "full_details":
  …, "report": …}`, where `report` is the Connections tab of My computer in the app. Without `--full`,
  each program's network addresses, ports, process numbers and folder are left empty.
- **Standard error** gets progress lines and, after a check, a summary of the requests sent (host
  and purpose, like the app's Requests sent page). `--quiet` turns them off.

## Examples

```text
vestige consent
echo "you@example.com" | vestige profile add-email
vestige check --fail-on high            # exit 3 if the score is high
vestige report --json --output report.json
printf '%s\n' "$PASSWORD" | vestige check --password-stdin --quiet
vestige generate --length 32 --avoid-look-alikes
```

## Where the data is

Like the app: the installed app's folder for a release build of the CLI, the development folder
for a development build, and a throwaway folder (emptied at every run, keys in memory only)
when `VESTIGE_DATA_DIR` names one. `VESTIGE_LOG=debug|info|warn` turns on logs on standard
error; they never contain personal data.

On Linux the database key is kept in the desktop's Secret Service (GNOME Keyring, KWallet),
like Windows Credential Manager on Windows. If no keyring service is running in your session,
every command that opens the data (`status`, `profile`, `consent`, `check`, `report`, `plan`)
stops with exit 5 and says why; Vestige never falls back to a key file. `generate`,
`connections`, `help` and `--version` work without it.
