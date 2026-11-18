# Security policy

## Reporting a vulnerability

Please report security problems **privately**, not in a public issue:

- Use GitHub's **"Report a vulnerability"** button on this repository's Security tab (private
  vulnerability reporting). It will be turned on when the repository becomes public.
- Include what you found, how to reproduce it, and which version or commit. Use fake data in
  your report: never your own or anyone else's real email addresses, passwords or results.

There is no bug bounty. Reports are answered on a best-effort basis by the maintainer
(infamous404).

## Supported versions

Vestige has not been released yet. Once it is, only the latest release receives security fixes.

## Scope

In scope: the Vestige app and its build tooling in this repository (data handling, the
encrypted database and keychain use, the network allowlist and ledger, the window hardening, the
release build). Out of scope: the third-party services Vestige queries (report to them), the
Microsoft Edge WebView2 runtime (report to Microsoft), and findings that need an attacker who
already controls your user account.

## How Vestige is built to limit harm

See [docs/threat-model.md](docs/threat-model.md): what is stored and for how long, what leaves
the computer, the host allowlist enforced in code, measured connections per release, and the
known limits.
