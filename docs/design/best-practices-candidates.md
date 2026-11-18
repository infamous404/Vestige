# Best-practices page: candidate list (draft for the owner's review, 2026-11-17)

Nothing here is in the app yet. Rules: no affiliate links or sponsors; written criteria per
category; a source URL and `last_verified` per entry; never "best" without criteria; text only,
Vestige never runs or installs anything; fr/en.

**Status of the facts below.** Read from a source on 2026-11-17 = "checked (search)"; that is a
search result summary or a project page, not yet a read of the official licence file or release
page. Every entry is re-checked on the official page (licence file, release page, audit report)
before it is written, and that date becomes its `last_verified`. "To confirm" = not checked yet.

## Criteria (proposed)

| Category | An entry must |
|---|---|
| Browsers | be open source; be maintained (a release in the last 6 months); run on Windows and Linux; have privacy-protective defaults or settings documented by the project |
| Extensions | be open source; show no ads and take no affiliate money; be maintained; say which browsers it works in |
| Password managers | have open-source clients; have at least one public third-party audit or government certification; encrypt end to end or store locally only; run on Windows and Linux; export your data |
| Two-step verification | be an open-source authenticator with encrypted backup and export, or a standard (FIDO2 / passkeys) rather than a brand |
| VPN | have open-source apps and public independent audits of no-logs claims; come with the warning that a VPN moves trust to its operator |
| Encrypted DNS | have a public privacy policy with no selling of data, support DNS over HTTPS or TLS, and say who runs it |
| Messaging and email | encrypt end to end by default (messaging) or offer it (email); have open-source clients; say honestly what audits cover |
| Disk and file encryption | built into the operating system first; otherwise open source with a public audit |
| Router and network | official guidance first; no product brands; advanced options marked as such |
| Self-hosting | be open source with active maintenance and documentation; marked "for advanced users" |
| Resources | be official or non-commercial, with a clear method and no affiliate links |
| Checking tools | say exactly what is uploaded or shared, before anything else |
| Debloat and OS privacy | be open source and readable before running; say whether changes can be undone; be maintained; warnings first |

## Candidates

### Browsers and extensions

| Entry | Licence | Open source | Maintenance | Audit / record | Source | Status |
|---|---|---|---|---|---|---|
| Firefox | MPL-2.0 | yes | to confirm | Mozilla security advisories (public) | https://www.mozilla.org/firefox/ | to confirm |
| Mullvad Browser | to confirm (MPL-2.0 expected) | yes | to confirm | made with the Tor Project; audit to confirm | https://mullvad.net/browser | to confirm |
| Tor Browser | to confirm | yes | to confirm | to confirm | https://www.torproject.org/ | to confirm |
| Brave | to confirm | yes | to confirm | to confirm; opt-in crypto/ads features must be described | https://brave.com/ | to confirm |
| uBlock Origin (Firefox) / uBlock Origin Lite (Chromium browsers) | GPL-3.0 (uBO Lite: checked (search)) | yes | uBO Lite releases in 2026 (search) | n/a; full uBO no longer runs on Chrome since Manifest V2 was turned off (search) | https://github.com/gorhill/uBlock , https://github.com/uBlockOrigin/uBOL-home | checked (search) |
| Privacy Badger (EFF) | to confirm (GPL-3.0 expected) | yes | to confirm | n/a | https://privacybadger.org/ | to confirm |

### Password managers and two-step verification

| Entry | Licence | Open source | Maintenance | Audit / record | Source | Status |
|---|---|---|---|---|---|---|
| Bitwarden | to confirm on GitHub (GPL-3.0 clients expected) | yes | active | 2025 assessments listed by Bitwarden (Cure53, ETH Zurich cryptography report, Unit 42 mobile, others) | https://bitwarden.com/help/is-bitwarden-audited/ | audits checked (search); licence to confirm |
| KeePassXC | to confirm in COPYING (GPL family) | yes | 2.7.11 released Nov 2025 (search); newer to confirm | ANSSI security visa CSPN-2025/16 for 2.7.9 on Windows 10 (valid to 2028); independent audit of 2.7.4 (2023) | https://keepassxc.org/ | checked (search) |
| Proton Pass | to confirm | to confirm | to confirm | to confirm | https://proton.me/pass | to confirm |
| Passkeys / FIDO2 security keys (standard, no brand) | n/a | n/a | n/a | FIDO Alliance standard | https://fidoalliance.org/passkeys/ | to confirm |
| Ente Auth | to confirm | to confirm | to confirm | to confirm | https://ente.io/auth/ | to confirm |

### VPN, Tor and encrypted DNS

| Entry | Licence | Open source | Maintenance | Audit / record | Source | Status |
|---|---|---|---|---|---|---|
| Tor (network and browser) | to confirm | yes | to confirm | to confirm | https://www.torproject.org/ | to confirm |
| Mullvad VPN | to confirm (GPL-3.0 expected) | apps yes | active | 2025: backend/API (X41 D-Sec), Android MASA (NCC Group), web app and installer (Assured); full-app audits every two years, last late 2024 (search) | https://mullvad.net/ | checked (search) |
| Proton VPN | to confirm | apps to confirm | to confirm | to confirm | https://protonvpn.com/ | to confirm |
| CIRA Canadian Shield (Canada) | service, n/a | no (service) | active | committed to yearly third-party privacy audits; 2020 auditor's report published; no selling of data; DNS over HTTPS and TLS; terms limit use to people living in Canada (search) | https://www.cira.ca/en/canadian-shield/ | checked (search); current policy to confirm |
| Quad9 | service, n/a | no (service) | to confirm | to confirm | https://quad9.net/ | to confirm |

### Messaging and email

| Entry | Licence | Open source | Maintenance | Audit / record | Source | Status |
|---|---|---|---|---|---|---|
| Signal | AGPL-3.0 (clients and server, search) | yes | active | protocol widely reviewed; past audits covered parts only; no up-to-date audit of the whole system found (search) — say so | https://signal.org/ | checked (search) |
| Proton Mail | to confirm | clients to confirm | to confirm | to confirm | https://proton.me/mail | to confirm |
| Tuta | to confirm | to confirm | to confirm | to confirm | https://tuta.com/ | to confirm |
| Thunderbird (with OpenPGP) | to confirm (MPL-2.0 expected) | yes | to confirm | to confirm | https://www.thunderbird.net/ | to confirm |

### Disk and file encryption

| Entry | Licence | Open source | Maintenance | Audit / record | Source | Status |
|---|---|---|---|---|---|---|
| BitLocker / Windows device encryption | proprietary (built in) | no | Windows | edition limits to confirm on Microsoft's page | https://support.microsoft.com/ (page to pick) | to confirm |
| LUKS (Linux) | to confirm | yes | built into Linux distributions | to confirm | distribution documentation (to pick) | to confirm |
| VeraCrypt | Apache-2.0 and TrueCrypt License 3.0 (search) | yes | 1.26.x releases in 2025 (search); current version to confirm | QuarksLab audit (2016, funded by OSTIF); TrueCrypt audit findings fixed (search) | https://veracrypt.io/ | checked (search) |
| Cryptomator | to confirm | to confirm | to confirm | to confirm | https://cryptomator.org/ | to confirm |

### Router and network hygiene

Official guidance first (Canadian Centre for Cyber Security pages on home networks and routers:
URLs to confirm). Advanced: OpenWrt (open source firmware; licence, supported devices and risks
to confirm). No router brands.

### Self-hosting (advanced users)

Nextcloud, YunoHost, Syncthing: licence, maintenance and documentation to confirm.

### Trustworthy resources

Privacy Guides (privacyguides.org), EFF Surveillance Self-Defense (ssd.eff.org), Get Cyber Safe
(Government of Canada), Canadian Centre for Cyber Security: method, licence of the content and
URLs to confirm.

### Checking tools

VirusTotal (owned by Google; **files and links you submit are shared with security companies
and searchable by other users** — the warning comes first), Have I Been Pwned (already a source
in Vestige), urlscan.io (scans can be public by default: to confirm). Each with what is shared.

### Canada and Quebec

Official sources: Canadian Centre for Cyber Security, Canadian Anti-Fraud Centre, Office of the
Privacy Commissioner of Canada, Commission d'accès à l'information du Québec, Get Cyber Safe;
CIRA Canadian Shield (above). URLs and French page names to confirm.

Quebec sovereignty projects (checked by search, 2026-11-17):

| Project | What it is (search) | Recommendation |
|---|---|---|
| Données Souveraines Québec (DSQ) | non-profit association founded in March 2026 that brings together organisations for data sovereignty and governance; membership for organisations; sources disagree on who leads it | **Not listed in v1.0**: it is an advocacy group for organisations, not a tool or guidance for individuals. Could be an information link later if the owner wants. |
| Fleurdelix | a GitHub project by one person describing a "sovereign operating system" for Quebec with local AI; maturity, licence and maintenance not established | **Not listed**: unverified (rule C). |
| Oriso | a Brossard company selling sovereign cloud hosting in Quebec (OpenStack), mainly for organisations; sources are mostly promotional | **Not listed for individuals**; possible later in the business tab, after checking. |

### Debloat and OS privacy (Windows and Linux)

Warnings first: create a restore point or backup; read the script before running it; never run
an unreviewed script; some changes can break updates or apps; Vestige never runs anything.

| Entry | Licence | Open source | Platforms | Undo | Source | Status |
|---|---|---|---|---|---|---|
| privacy.sexy | AGPL-3.0 (search) | yes | Windows, macOS, Linux (search) | shows each script and its effect; revert scripts to confirm | https://privacy.sexy/ , https://github.com/undergroundwires/privacy.sexy | checked (search) |
| Win11Debloat | MIT (search) | yes | Windows 10/11 | to confirm | https://github.com/Raphire/Win11Debloat | checked (search) |
| Chris Titus Tech WinUtil | to confirm | to confirm | Windows | to confirm | https://github.com/ChrisTitusTech/winutil | to confirm |
| O&O ShutUp10++ | freeware, closed source | no | Windows | yes (per vendor, to confirm) | https://www.oo-software.com/shutup10 | **fails the open-source criterion**; mention only if the owner wants a closed-source exception |
| Windows' own privacy settings | n/a | n/a | Windows | yes | Microsoft privacy pages (to pick) | to confirm |
| Linux: distribution's own privacy and firewall settings | n/a | n/a | Linux | yes | distribution documentation (to pick) | to confirm |

## Sources used for this draft (search, 2026-11-17)

- Bitwarden audits: https://bitwarden.com/help/is-bitwarden-audited/
- KeePassXC ANSSI visa: https://www.privacyguides.org/news/2025/11/25/keepassxc-awarded-anssi-security-visa/
- Mullvad 2025 audits: https://mullvad.net/en/blog/mullvad-review-of-2025 ; https://www.x41-dsec.de/security/research/news/2026/01/20/mullvad/
- CIRA Canadian Shield: https://www.cira.ca/ ; 2020 privacy audit report (CIRA)
- VeraCrypt: https://veracrypt.io/en/News.html
- Signal licensing and audits: https://github.com/signalapp (licence files to read)
- uBlock Origin Lite: https://github.com/uBlockOrigin/uBOL-home
- privacy.sexy: https://github.com/undergroundwires/privacy.sexy
- Win11Debloat: https://github.com/Raphire/Win11Debloat
- Données Souveraines Québec: https://www.donneessouveraines.quebec/
- Fleurdelix: https://github.com/dominiquedelaire/Fleurdelix
- Oriso: https://oriso.com/fr/ ; Les Affaires, 2026-09-23 edition
