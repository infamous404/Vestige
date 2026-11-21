# Contributing to Vestige

*[Version française](CONTRIBUTING.fr.md)*

Thank you for helping. Vestige is a privacy tool, so a few rules matter more than usual. Read
[PRINCIPLES.md](PRINCIPLES.md) first; this page is the practical part.

## Before you start

- **Security problems** go through [SECURITY.md](SECURITY.md), never a public issue.
- **Ask first** (open an issue or a discussion) before adding a dependency, a network host, an
  `unsafe` block, a new language besides Rust, or a big change. These are the maintainer's
  decisions, and a pull request that adds one without asking will not be merged as is.
- Vestige is a **self-check** tool. Features that look up other people, or many people at once,
  are out of scope.

## Set up and check

Follow the quick start at the top of [docs/development.md](docs/development.md) (Windows and
Linux, exact versions). Before every pull request:

```text
cargo xtask ci                  # fmt, clippy -D warnings, all tests
cargo xtask privacy-scan        # nothing personal in your files
cargo deny check                # licences and advisories
```

Turn on the pre-push privacy check once per clone: `git config core.hooksPath .githooks`.

## Rules for a change

- **Rust only**, plain CSS for styling. No Node, npm or JavaScript build step.
- **Fake data only** in tests, fixtures, examples and screenshots: `example.com`,
  `example.org`, `.test`, obviously made-up names and usernames. Never a real address, result
  or key.
- **Nothing about you or your computer**: no user or computer name, home path, IP address or
  network name in any file, commit or build output. Commit with your GitHub "noreply" address.
- **Both languages**: every text the user sees exists in `crates/i18n/locales/en-CA/main.ftl`
  and `fr-CA/main.ftl`. French uses « » quotes, ’ apostrophes and a non-breaking space before
  `:`; the tests check missing keys, unused keys and words to avoid.
- **Both systems**: anything that touches the operating system works on Windows and Linux, behind
  one platform interface (`cfg`), not scattered checks.
- **Claims only as measured**: docs say what was tested, and what was not.
- **Tests**: new logic comes with tests. Network code is tested against a local mock server,
  never live services.

## Editing data files (no code needed)

- Best practices: `crates/practices/best-practices.yaml`, guide in
  [docs/best-practices-editing.md](docs/best-practices-editing.md), check with
  `cargo xtask check-practices`.
- Known programs (My connections): `crates/connections/known-programs.yaml`, guide in
  [docs/known-programs-editing.md](docs/known-programs-editing.md).
- Remediation cards: `crates/remediation/guides/*.yaml`, guide in
  [docs/remediation.md](docs/remediation.md). Paths are copied from official help pages; a
  French step is marked verified only with an official French page as its source.

## Licence

Vestige is licensed under Apache-2.0. By contributing, you agree that your contribution is
licensed under the same terms (Apache-2.0, section 5). Data crates keep their own licences
(see [NOTICE](NOTICE)).
