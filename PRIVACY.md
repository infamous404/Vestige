# Privacy

Vestige has no account, no telemetry, no analytics, no crash reporting and no update check. The
details, with measurements, are in [docs/threat-model.md](docs/threat-model.md); the list of
every host Vestige can contact is in [docs/egress.md](docs/egress.md).

## What leaves your computer

Only when you press a button that starts a check, and never in offline mode:

| Check | Sent to | What they receive |
|---|---|---|
| Home, **Check**: email addresses | XposedOrNot | Each email address you added, and your IP address |
| Home, **Check**: usernames (after a one-time notice) | Each website of the WhatsMyName list, directly | A request for that username's public page, and your IP address |
| Password maker, **Is my password safe?** (or the command line), optional | Pwned Passwords | A 5-character part of the password's SHA-1 fingerprint, and your IP address. Never the password |

Nothing else sends anything:

- **Phone numbers** are read on this computer, from data bundled in the program.
- **Clean a file** reads files on this computer and writes the clean copy next to the original.
- **My computer** (Connections, Wi-Fi, Traffic, Firewall) reads this computer's own tables and
  settings. Country and network operator come from a database bundled in the program. No
  reverse lookup, no request.
- **Expert mode** (packet capture, off by default) reads packet headers through the Npcap or
  libpcap you installed, while you watch Traffic. Packet contents are never kept; server names
  come from the DNS answers your computer already received.
- My plan, Past checks, Learn, the PDF and JSON exports and the command-line tool's reports make
  no request.

Every request is listed on the **Requests sent** page (in memory, cleared when you close
Vestige). Hosts outside the allowlist are refused in code.

## What stays on your computer

In an encrypted database (SQLCipher), with its key in the system's keychain (Windows Credential
Manager, or the Secret Service on Linux):

- your email addresses, usernames and phone numbers;
- the latest result, a reduced history (24 months), and saved leak lookups (30 days);
- your settings, and the steps you added to your plan;
- only if you turn them on (Traffic, off by default): a summary per day (7, 30 or 90 days:
  program name, data on Linux, new connections, number of servers, countries; never addresses
  or times), and the names of programs seen on the internet.

Never kept: a password, a "Check a name once" or "Check a number once" result, the My
computer readings, Traffic's live list, anything read by packet capture.

## Deleting your data

Settings → **Delete all my data** removes the database, the cache and the keychain entries.
Removing an item from Your information removes what Vestige kept about it; you have 10 seconds
to undo before it is removed.

## Outside Vestige's control

On Windows the window uses Microsoft Edge WebView2, which has its own diagnostic data and
sometimes opens a connection to Microsoft by itself; this is measured and explained in the
threat model. A VPN or Tor for the whole computer is needed to hide your IP address from the
services above.
