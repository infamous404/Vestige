# My connections: design notes (v1.0; review 1 built 2026-11-17, review 2 not yet)

Findings from a spike on 2026-11-17, rewritten without any measurement of a real machine.
Examples use fake programs and documentation IP ranges (`192.0.2.0/24`, `198.51.100.0/24`,
`203.0.113.0/24`). Mockup: [`my-connections-mockup.html`](my-connections-mockup.html) (open it
in a browser; FR/EN and Advanced buttons).

## What the feature is (owner's decisions)

- A **live snapshot** of which program on this PC is connected to which server, with the
  country and network owner from an offline database, plain-language fr/en explanations, an
  "Is this normal?" summary first and an "Advanced" toggle for details.
- Never saved: not to disk, history, PDF or logs. No reverse DNS, no network lookups (the
  Network ledger stays empty for this feature). Demo mode and screenshots use fake connections.
- Vestige never blocks or ends a program and never changes the firewall.
- No packet capture and no Npcap in v1.0 (optional add-on in LATER).
- **Wi-Fi card:** protection type, encryption and signal bars only. Never the network name,
  BSSID or channel; never a location request.

## What Windows allows without administrator rights

Checked against Microsoft's documentation and by a test program run as a normal user.

| Information | Without admin | Notes |
|---|---|---|
| TCP and UDP connection tables with the owning process ID | Yes | `GetExtendedTcpTable` / `GetExtendedUdpTable` document no admin requirement. |
| Program **name** for each connection | Yes, for every process | From the system process list, including services and other users' processes. |
| Program **file path** | Only for the user's own, non-elevated processes | Services, security software and elevated apps cannot be opened: no path, so no "where is this file". |
| Which service inside `svchost.exe` owns a connection | No (not reliably) | Show "Windows service (svchost)". |
| Recently closed connections (time-wait) | Owned by PID 0 | Show as "recently closed", not as a program. |
| Remote address for UDP | No such thing | UDP rows only show which programs listen; show them as a count. |
| Bytes per program | **No** | Turning on per-connection counters (`SetPerTcpConnectionEStats`) needs the Administrators group (Microsoft Learn); ETW and the data-usage database need admin too. Belongs to the capture add-on. |
| Bytes per network adapter (all programs together) | Documented as readable | Not needed for v1.0. |
| Wi-Fi protection type, encryption, signal bars | Yes, even with location services off | WinRT `NetworkInformation.GetInternetConnectionProfile` → `NetworkSecuritySettings`, `GetSignalBars` (safe Rust through the `windows` crate). |
| Wi-Fi channel, band, signal in dBm, nearby networks | Only with location consent | Gated since the fall 2024 Windows release (Microsoft: "Changes to API behavior for Wi-Fi access and location"); `netsh wlan` refuses too. Out of scope by decision. |

## Dependencies (approved 2026-11-17)

- `windows` 0.62 (same version as the app) with the WinRT networking features for the Wi-Fi
  card, and the IP Helper / process APIs for the connection table if they can be used without
  `unsafe` in our code; otherwise `netstat2` (MIT OR Apache-2.0) and `sysinfo` (MIT), both
  already in `Cargo.lock` for xtask, with the reason stated when proposed.
- `maxminddb` (ISC) to read the database, from bytes only (`Reader::from_source`), never
  `open_mmap` (RUSTSEC-2025-0132 concerned `open_mmap` before 0.27).
- **DB-IP Lite** (CC BY 4.0), country and ASN editions, bundled in a data-only crate with a
  SHA-256 test, refreshed by hand before a release; the app shows the edition month.
  Attribution: "IP Geolocation by DB-IP" with a link to DB-IP.com (shown as text). Their terms
  of service must be read before adding it. Download sizes (November 2026, compressed):
  country 8.1 MB, ASN 9.2 MB; uncompressed size and the installer growth to measure.
  Alternative: IPLocate (CC BY-SA 4.0, attribution to IPLocate.io).

## Accuracy limits the app must state

- DB-IP calls its free edition "a subset of the full database with reduced coverage and
  accuracy". The country is approximate and never proof.
- The country is where the server's address is located or registered, not where the company
  is; content networks, cloud providers and VPNs make it misleading.
- "Expected" needs a written rule: a small bundled list of known programs and Windows
  components, reviewed like the remediation cards. Anything else is "Take a look", never
  "dangerous".

## Pages (see the mockup)

1. **Overview:** "Is this normal?" in plain words, three counts (programs, servers,
   countries), and a note that it is a snapshot taken on Refresh, not a recording.
2. **My Wi-Fi:** protection, signal, encryption (Advanced); says the network name is not read
   and why the channel is missing.
3. **Connections now:** one row per program: plain description, country, network owner, and a
   tag (Expected / Windows / Take a look / System). Says why bandwidth is missing.
4. **Details panel:** one plain sentence, country (approximate), network owner, seen since;
   Advanced adds address, network number, file path and process ID; "What you can do";
   attribution and accuracy limits.

Design notes: Windows shows flag emojis as two letters, so use country names. Example rows in
the mockup: Firefox → Canada, "Example Cloud Inc."; an unknown `updater.exe` →
`203.0.113.42:443`, Netherlands, "Example Hosting B.V." (all fake).

## Build plan (two reviews)

1. Connection list and "Is this normal?" summary (no country yet), Wi-Fi card, fr/en, fake
   data for demo mode and tests, guard tests that nothing is persisted or logged.
2. DB-IP country and network owner, attribution in the page and Settings → Data sources,
   accuracy text, installer size measured.

## Linux (review 1)

- Connection tables: `/proc/net/{tcp,tcp6,udp,udp6}`, parsed with the standard library
  (`crates/connections/src/procnet.rs`, tested on every system with made-up rows).
- Socket to program: the inode of each socket is matched with the `socket:[inode]` links in
  `/proc/<pid>/fd`. **Without root**, the `fd` folders of other users' processes cannot be
  read, so connections of system services (resolver, NetworkManager, CUPS...) and other users
  have no program: the page counts them as unidentified and says root would be needed.
- Names from `/proc/<pid>/comm` (readable for all; at most 15 characters, hence
  `systemd-resolve` in the list); folders from `/proc/<pid>/exe` (own processes only).
- Type-checked for Linux (`cargo clippy -p vestige-connections --target
  x86_64-unknown-linux-gnu --all-targets`, 2026-11-17: no errors or warnings). Not yet run on
  Linux: that needs WSL2 or Docker (owner's approval first). The parser tests run on Windows.
