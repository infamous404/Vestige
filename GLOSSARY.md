# Glossary

*[Version française](GLOSSARY.fr.md)*

The words Vestige uses, in plain language.

| Word | What it means |
|---|---|
| **Allowlist** | The short list of internet addresses Vestige is allowed to contact. Anything else is refused before it is sent. |
| **Breach** (data breach) | When a company loses control of the information it keeps about its users, and that information ends up where it should not be. |
| **Clipboard** | Where your computer keeps what you copied, until you paste it. Vestige empties it 30 seconds after copying a generated password, if it still holds that password. |
| **Encryption** | Turning information into unreadable code that only someone with the right key can turn back. Vestige encrypts everything it saves on your computer. |
| **Exposure** | How much of your personal information can be found or has leaked: in breaches, in public profiles, in reused passwords. |
| **Finding** | One thing Vestige found, such as your address in a breach or a public profile under your username. Each finding adds points to your score. |
| **Hash** | A short fingerprint computed from a piece of data. The same data always gives the same fingerprint, but the fingerprint does not give the data back. |
| **IP address** | The number that identifies your internet connection. Every website you contact sees it. A VPN or Tor hides it. |
| **k-anonymity** | How Vestige checks a password without sending it: it sends only the first 5 characters of the password's fingerprint (hash), shared by many other passwords, and compares the rest on your computer. |
| **Keychain** (keyring) | The safe place your system keeps secrets: Windows Credential Manager on Windows, the Secret Service (GNOME Keyring or KWallet) on Linux. Vestige keeps the key to your data there, never in a file. |
| **Masked** | Partly hidden: `j•••@e•••.com` instead of a full address, so a screen, a log or an export does not show it. |
| **Network ledger** | The page in Vestige that lists every request it sent: when, to which service, why, and how much data. Nothing personal is in it. |
| **Offline mode** | A setting that blocks every lookup. Vestige then shows only what it saved before. |
| **Open source** | The program's source code is public, so anyone can read, check and improve it. Vestige is open source under the Apache-2.0 licence. |
| **Password manager** | A program that creates and remembers a different strong password for every site, so you only remember one. |
| **Phishing** (French: hameçonnage) | A fake message or site that pretends to be someone you trust, to get your password or money. |
| **Public profile** | A page about you on a website that anyone can see without signing in. |
| **Risk score** | A number from 0 to 100 that sums up your exposure. Vestige shows how many points each finding adds. |
| **Simple / Advanced** | How much detail the window shows. Simple: few words and one next step. Advanced: everything. It never changes what Vestige checks or sends. |
| **Telemetry** | Information a program sends about how you use it. Vestige sends none. |
| **Throwaway folder** | A temporary data folder used for tests and demos, so your real data is never touched. |
| **Tor** | A free network that hides your IP address by passing your traffic through several volunteers' computers. |
| **Two-factor authentication** (2FA, two-step verification) | Signing in with your password plus a second proof, such as a code from an app. A stolen password alone is then not enough. |
| **Unverified breach** | A breach the lookup service has not been able to confirm. Vestige shows it, labelled, and counts it at half its points. |
| **VPN** | A service that sends your internet traffic through its own servers, hiding your IP address from the sites you visit. You then have to trust the VPN instead. |
| **WebView2** | The Microsoft component Vestige uses on Windows to draw its window. It makes at least one connection to Microsoft that Vestige cannot turn off (documented in the threat model). |
