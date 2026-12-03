# Privacy

Vestige has no account, no telemetry, no analytics, no crash reporting and no update check. The
details, with measurements, are in [docs/threat-model.md](docs/threat-model.md); the list of
every host Vestige can contact is in [docs/egress.md](docs/egress.md).

## What leaves your computer

Only when you press a button that starts a check, and never in offline mode:

| Check | Sent to | What they receive |
|---|---|---|
| Home, "Check": email addresses | XposedOrNot | Each email address you added, and your IP address |
| Password maker, "Is my password safe?" (or first run), optional | Pwned Passwords | A 5-character part of the password's SHA-1 fingerprint, and your IP address. Never the password |
| Username checks (optional) | Each website of the WhatsMyName list, directly | A request for that username's public page, and your IP address |

Files you clean (Clean a file) are never sent anywhere: Vestige reads them on this computer and
writes the clean copy next to the original. Phone numbers are never sent anywhere: Vestige reads them on this computer, from data bundled in
the program.

Every request is listed on the Requests sent page (in memory, cleared when you close Vestige). Hosts
outside the allowlist are refused in code. My connections, the password generator, the best
practices page, the PDF and JSON exports make no request.

## What stays on your computer

In an encrypted database (SQLCipher), with its key in the operating system's keychain: your
email addresses, usernames and phone numbers, the latest result, a reduced history (24 months), saved breach
lookups (30 days) and your settings. Never a password. A "Check this username" result and the My
connections snapshot are never saved.

## Deleting your data

Settings → **Delete all my data** removes the database, the cache and the keychain entries.

## Outside Vestige's control

On Windows the window uses Microsoft Edge WebView2, which has its own connections and
diagnostic data; they are measured and explained in the threat model. A VPN or Tor for the whole
computer is needed to hide your IP address from the services above.
