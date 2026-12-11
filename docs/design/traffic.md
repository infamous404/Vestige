# Traffic (My computer): design

Status: **approved by the owner on 2026-12-05, with additions** (sections 0, 1.1, 4.1, 12, 13
and the answers in section 11). **Phases 1 to 4 built on 2026-12-05** (the Windows firewall
reader waits for the `windows-registry` approval, section 2); phase 5 and expert mode wait for
the owner's review.

Goal: show in plain words **which programs talk to the internet, to where, and how much**,
live, **without packet capture**, without admin rights and without a new system driver.

Clean-room: Vestige's own design and code. Sniffnet and GlassWire were looked at as ideas only
(a live list per program, a small graph, "first time on the internet"); no code, layout, text,
icons or names are taken from them.

Goal (owner, 2026-12-05): the best possible, easy-to-understand network monitor in Vestige's
style: calm for beginners, detailed for experts, cleaner and clearer than Sniffnet or GlassWire.

## 0. Clean-room research: what users praise and complain about

Read on 2026-12-05 from public pages only (product sites, README, help pages, the public issue
list sorted by votes, public reviews). **No source code of either project was opened or
copied.** Sources: sniffnet.app, the Sniffnet README and its most-upvoted GitHub issues;
glasswire.com (home, features, help and user guide pages) and two public reviews on
SourceForge.

Sniffnet (open source, packet capture through Npcap / libpcap, needs capture rights):
- Praised: easy to use compared with classic packet analysers, free and open source, many
  languages, a security-first stance, real-time charts, country and network owner per host,
  thumbnail (mini window) mode, custom notifications.
- Most requested: a web or remote interface, packaging, a container image, a performance
  benchmark, keyboard shortcuts, **a way to turn off the update check**, TLS fingerprinting,
  **blocking traffic (firewall)**. Several requests ask for less friction (packaging) and more
  control (update check off).
- It works at the packet level, so it needs elevated capture rights on most systems.

GlassWire (closed source, Windows service):
- Praised: shows clearly what the computer talks to and when, a graph where clicking a spike
  shows the apps and hosts behind it, "first network activity" alerts for new apps, local-only
  history, a light and easy look.
- Complained about: the move to a subscription, account and sign-in friction, network map
  accuracy. Its own help pages say "first network activity" alerts are frequent at first and
  offer snooze and off switches, which suggests alert noise is a known issue.
- Its blocking works by driving the built-in Windows Firewall rather than its own driver.

Takeaways for Vestige (best practices we adopt):
1. **No account, no subscription, no update ping, ever** (already Vestige's rules); say so on
   the page's end note.
2. **Calm by default**: no pop-up alerts; "first time on the internet" is a quiet line in the
   list, session-only by default (owner's answer 5), never a notification storm.
3. **A graph you can question**: every chart has a text equivalent, and selecting a moment
   shows which programs were active then (Advanced).
4. **Honest about what the system gives**: no packet capture in the default mode, so we say what
   is counted (TCP on Linux, activity on Windows) and what is not (UDP), in plain words.
5. **Country and network operator per server, offline only**, with "approximate, never proof".
6. **Read-only firewall view**: users of both tools ask about blocking; Vestige shows the
   firewall's state and rules in plain words but never changes them.
7. **Keyboard reachable**, with visible focus; a requested gap in Sniffnet.
8. **Low CPU**, measured and published (section 4), since performance is a recurring question.

Where it lives: a third tab on My computer, **Connections · Wi-Fi · Traffic**. It reuses what
My computer already has: the connection snapshot (`vestige-connections`), the known-programs
list, the "take a look" rules, the bundled DB-IP country and network operator, the
`UserAsked` proof (nothing is read until the user asks) and the section tabs.

## 1. What each system gives without admin rights

Researched for this design (official documentation, and the code of the Rust crates already in
`Cargo.lock`). "Verified" means read in the documentation or the crate's source; the items marked
**spike** must be checked on a real machine before we build them.

### Windows

| Need | Source | Without admin? | Notes |
|---|---|---|---|
| Live connections per program (TCP, UDP), with process number | IP Helper `GetExtendedTcpTable` / `GetExtendedUdpTable` (through `netstat2`, already used) | **Yes** | Already built for My computer. UDP shows the local port only: no remote address for most UDP sockets. |
| Bytes sent / received **per TCP connection** | `GetPerTcpConnectionEStats` (`TCP_ESTATS_DATA_ROD_v0`: `DataBytesOut`, `DataBytesIn`) | **No** | The counters stay off until `SetPerTcpConnectionEStats` turns them on for each connection, and Microsoft documents that only a member of the Administrators group can call it. Without admin, the read fails or returns nothing. |
| Bytes **per program**, live | Event Tracing for Windows (kernel network events), as used by Resource Monitor | **No** | Needs admin (or the "Performance Log Users" group). Also a heavy event stream. Not for v1. |
| Bytes **per program**, by period | WinRT `ConnectionProfile.GetAttributedNetworkUsageAsync` (bytes sent and received per app for a time range) | **Spike** | Safe WinRT call in the `windows` crate already used for the Wi-Fi card (`Networking_Connectivity`). The documentation lists the `networkDataPlanProvisioning` capability (a packaged-app capability) and gives no freshness; Microsoft's own example is a plain console program. To check: does it work unpackaged, with no admin, and how fresh is it (minutes or hours)? If it works, it gives "used today" per program, **not** live numbers. |
| Bytes for the **whole computer**, live | Per-network-adapter counters (`GetIfEntry2`, or `sysinfo`'s network list) | **Yes** | One total for all programs. `sysinfo` (already a dependency) needs its `network` feature turned on: asked below. |
| Bytes from the Windows usage history (SRUM) | System Resource Usage Monitor database | **No** | The file is locked by the system and needs admin. Never read. |
| UDP bytes | none | **No** | No per-socket UDP counters exist without capture. |

**Honest summary for Windows:** without admin, Vestige can show live **who talks to where**
(programs, servers, countries, operators, how many connections, new ones as they appear) and a
**live total for the whole computer**. It **cannot** show live bytes per program or per
connection. Per-program totals for a period are possible only if the WinRT spike works.

### Linux

| Need | Source | Without root? | Notes |
|---|---|---|---|
| Live connections (TCP, UDP) | `/proc/net/tcp`, `tcp6`, `udp`, `udp6` (already used, std only) | **Yes** | Already built. |
| Which program owns a connection | socket inode → `/proc/<pid>/fd` | **Partly** | Only for the user's own programs. Sockets of system services (other users) show as "a system program" without a name. Already the case on My computer. |
| Bytes sent / received **per TCP connection** | `sock_diag` netlink (`NETLINK_SOCK_DIAG`, `INET_DIAG_INFO` → `struct tcp_info`: `tcpi_bytes_acked`, `tcpi_bytes_received`, `tcpi_bytes_sent`) | **Yes (to confirm in the VM)** | This is what `ss -ti` reads. The kernel lets an ordinary user list every TCP socket with `tcp_info`. Counters start when the connection opens, so a connection that was open before watching started shows its whole life; Vestige counts only the growth while watching. |
| Bytes per program | sum of its TCP connections | **Partly** | Same ownership limit as above. |
| Bytes for the whole computer | `/sys/class/net/*/statistics/{rx,tx}_bytes` | **Yes** | std only. Loopback excluded. |
| UDP bytes | none (`sock_diag` gives UDP memory use, not bytes) | **No** | Same as Windows. |
| Per-process network accounting (cgroups, eBPF, nethogs) | | **No** | Needs root or capture rights. Not for v1. |

**Honest summary for Linux:** without root, Vestige can show live **who talks to where** and
**live bytes per TCP connection**, summed per program for the user's own programs, plus the
computer's live total. UDP traffic (video calls, games, some VPNs, QUIC in browsers) is counted
in the computer's total only.

### 1.1 Spike results (phase 1, 2026-12-05)

**Windows, `ConnectionProfile.GetAttributedNetworkUsageAsync`** (throwaway program, outside the
repository, not merged):
- It **works unpackaged and without administrator rights** (the capability listed in the
  documentation was not needed).
- It is **fresh**: the last-2-minutes window changed between runs 90 seconds apart.
- The usage is recorded on the connection profile of the network adapter, not always on the
  profile Windows reports as "the internet connection"; all profiles must be asked.
- **But it does not give usage per program here**: on the test computer, every byte of the
  last hours fell into one or two entries (one with a short identifier and no name, one with
  no identifier at all). Desktop programs were not listed one by one. Whether another setup
  (other adapters, other Windows editions) attributes per program was not tested.
- **Decision (per the build order):** phase 4 on Windows is the **activity timeline**
  (connections over time), not per-program byte totals. The attributed-usage call is not used.

**Linux, `sock_diag`:** not run yet (no Linux machine in this session). The spike command is
`cargo run -p vestige-connections --example sock_diag_probe` (Linux only); it prints counts
only (TCP sockets seen, how many came with byte counters, how many belong to another user)
and goes in the owner's Linux VM session (CLAUDE.md). Until then the Linux byte counters are
marked "not yet confirmed on a real Linux machine" in this design and in the decisions log.

### What both lose, and how we say it

- **QUIC / HTTP/3** (browsers, video) runs over UDP: shown as a connection where the system
  reports a remote address, never with bytes. Browsers will often look smaller than they are.
- Traffic inside a VPN tunnel: the program talks to the VPN, the VPN program carries the bytes.
- Short connections that open and close between two samples (1–2 s) can be missed.
- Every number is labelled: "about", "TCP only", "since you started watching".

## 2. Dependencies and `unsafe`

No `unsafe` in Vestige code outside `app/webview2` and `crates/capture` (expert mode, section
13.2). No new system driver; no capture library shipped.

| Need | Option | Status |
|---|---|---|
| Linux TCP bytes | `netlink-packet-sock-diag` =0.4.2, `netlink-sys` =0.8.8, `netlink-packet-core` =0.7.0, `netlink-packet-utils` =0.5.2 | **Approved (owner, 2026-12-05).** Already in `Cargo.lock` at these exact versions (they come with `netstat2` for Linux, which Vestige builds only on Windows), so `cargo deny` and `cargo audit` already cover them. Using them directly makes them part of the Linux build. `netlink-packet-sock-diag` decodes `tcp_info` (bytes fields checked in its source) and has no `unsafe`; `netlink-sys` holds the socket calls (its `unsafe` stays inside it, like `netstat2` on Windows). Alternative: build `netstat2` on Linux too, but it does not return the byte counters. |
| Computer total, Windows | `sysinfo` `network` feature (same =0.40.1) | **Approved (owner, 2026-12-05)**, on condition that `cargo tree` shows no new crate. |
| Per-program "used today", Windows | `windows` 0.62, features already enabled | **Spike done: not usable** (section 1.1). |
| Firewall state and rules, Windows | registry, read-only (`windows-registry` =0.6.1) | **Approved (owner, 2026-12-06); built.** Already compiled into Vestige (through `reqwest` → `hyper-util`): `cargo tree` added `windows-registry`, `windows-result` and `windows-strings` under `vestige-connections` only, all already in the lock; `cargo deny` and `cargo audit` pass. Safe API, MIT OR Apache-2.0; keys opened read-only. |
| Packet capture (expert mode) | `libloading` =0.9.1 in `crates/capture`, own parsers (section 13) | **Approved (owner, 2026-12-06); built.** The lock gains `libloading` 0.9.1 only (its `cfg-if` and `windows-link` were already there); `cargo deny` and `cargo audit` pass. |
| Firewall state, Linux | configuration files, standard library only | No dependency. |
| Timeline graph | inline SVG in Leptos, like the Past checks chart | No dependency. |

## 3. Behaviour and privacy rules

- **Nothing is read before the user clicks "Start watching".** Same rule and same `UserAsked`
  proof as My computer; opening the tab reads nothing. "Remember my choice" is **not** offered
  for watching: it always starts by hand.
- While watching: a clear **"Watching"** indicator on the tab (shape + word, never colour
  alone) and in the top bar ("Watching traffic"), a **Stop** button, and the elapsed time.
- Watching **stops** when the user clicks Stop, leaves My computer, closes the window, turns
  on demo mode, or after **60 minutes** (a notice says so and offers to start again). Leaving the
  Traffic tab for another My computer tab keeps watching (the indicator stays).
- **Memory only by default.** Samples live in a ring buffer in the backend; Stop or leaving
  clears them. The window gets only what it shows (program names, masked home folder,
  country, operator, rounded numbers).
- **Optional saving, off by default** (Settings → Privacy and data, Advanced, visible in Simple
  while on): saves a **daily summary per program** (program name, bytes in/out, countries,
  number of servers), never addresses, ports or times of day; encrypted in the database;
  kept **30 days** (choice 7 / 30 / 90); removed by "Delete all my data"; never in exports,
  history, PDF or logs.
- **No reverse DNS.** Servers are shown by address, country and network operator from the
  bundled DB-IP data only. A later opt-in "Look up server names" would send each address to
  the system's DNS resolver: it is **not** in this design's build phases; if the owner wants it,
  it gets its own design, a warning, and an entry in Requests sent.
- **No network request at all** from this feature. Requests sent shows nothing new; a test
  proves it.
- **First time on the internet (opt-in, off by default):** while watching, Vestige notes a
  program it has not seen talk to the internet before and shows "First time Vestige sees this
  program on the internet". To remember across sessions it must save **program names only**
  (encrypted, per computer, removable, in "Delete all my data", never exported). Same trade-off
  as "I know this program" (Later list): the saved names reveal which software is used; and a
  fake program with the same name looks known, so the temporary-folder and imitation checks
  always win. Without the opt-in, "first time" means "first time since you started watching".
- Logs: counts only (samples taken, programs seen), never names, addresses or bytes per
  program.

## 4. Performance

### 4.1 Dashboard design principles (owner, 2026-12-05)

- One quiet look, one accent colour (the app's `--accent`), the same design system, tokens and
  components as the rest of Vestige (cards, tabs, badges with a shape, pill filters).
- Honest numbers: always a unit (kB, MB, "connections"), "about" wherever a number is an
  estimate, "TCP only" wherever UDP is missing.
- Charts where they help more than text (the computer's activity over time, one small chart
  per program in Advanced), each with a text equivalent.
- Clear empty and loading states: "Waiting for the first reading…", "No program is using the
  internet right now.", never a blank card.
- Screenshot check at a small window (under 720 px, Menu button), the default window and full
  screen, in both themes.

### 4.2 Speed and memory

- One sample every **2 s** (1 s in Advanced if the user chooses it); a sample is one connection
  table read, one byte-counter read (Linux netlink dump; Windows adapter counters) and DB-IP
  lookups only for addresses not seen yet (cached for the session).
- Work happens on a background thread in the backend; the window polls a change counter (the
  pattern already used by Clean a file) and fetches only when something changed.
- Caps: **30 minutes** of per-program history at 2 s (900 points × at most 200 programs),
  **2,000** distinct servers per session, oldest dropped first; a note says when a cap is hit.
- Target: under **1 % of one CPU core** on average while watching, measured on both systems
  (phase 1 exit check).
- **Measured on Windows (2026-12-06)**, release build, throwaway data folder, real watching
  (never screenshotted), 60 s per run, as % of one core:
  - Vestige's own process: **0.4 to 0.8 %** (Simple 0.42 / 0.70, Advanced 0.57 / 0.83 over
    two runs). Before two fixes it was 1.2 %: one reading took about 25 ms, of which 0.6 ms
    for the connection table, about 9.5 ms for the process list and about 14 ms for the
    adapter counters. Now the process list is refreshed only for programs not seen yet, and
    fully every 30 s (a reused process number is caught then; sysinfo compares start times).
    The adapter counters stay: sysinfo also re-reads every adapter's addresses
    (`GetAdaptersAddresses`) and has no option to skip it; doing better needs `unsafe` IP
    Helper calls, which Vestige does not make.
  - The window (WebView2, 6 processes) adds **about 2 to 4.5 %** while it redraws the live
    view (0.36 % with the tab open and not watching). Down from 6.5 %: the page is now built
    once, each part redraws only when its own data changed, and program rows are keyed.
  - Numbers move with the computer's real activity. Linux: not measured yet (Linux VM
    session).

## 5. Views

### Simple

- Before watching: one sentence on what is looked at and what is not, and one button
  **Start watching**.
- While watching: a calm summary, then only what is worth a look.
  - "3 programs are using the internet right now."
  - The computer's total: "About 2.4 MB received and 310 kB sent since you started watching."
  - "Worth a look": only programs tagged "take a look" by My computer's existing rules (in a
    temporary or Downloads folder, imitating a system program, a listed name in another
    folder), and on Linux any single program above 50 MB sent while watching. Nothing else is
    flagged; heavy downloading is not suspicious by itself.
  - "Nothing worth a look right now." when the list is empty.
  - Folded "See all programs" with name, a one-word activity (Quiet / Active / Busy) and the
    countries.
- No addresses, ports, protocols or graphs in Simple.

### Advanced

- The full live list, one row per program: sending now, receiving now (Linux; Windows shows
  "—" with the reason), total this session, number of servers, countries, tag.
- Sort (activity, name, total), search, filter (tag, country).
- A small **timeline** per program (opens with the row): activity over the last minutes. On
  Linux bytes per second; on Windows the number of open connections over time, labelled so.
- **Per-server detail** inside a program: address, country, network operator, port,
  protocol, data in/out (Linux TCP), first seen. "Approximate, never proof" under the country.
- The computer's live total at the top, with the "TCP only / UDP not counted" note per system.

## 6. Sketches

Simple, while watching (English):

```
My computer
See which programs on this computer use the internet.

[ Connections ] [ Wi-Fi ] [ Traffic ]

  ● Watching · 2 min                                   [ Stop ]

  3 programs are using the internet right now.
  About 2.4 MB received and 310 kB sent since you started watching.

  Worth a look
  ┌──────────────────────────────────────────────────────────────┐
  │ ▲ setup-helper.exe                                           │
  │   Runs from the Downloads folder. It talks to Germany.       │
  │   Why is this worth a look?  >                               │
  └──────────────────────────────────────────────────────────────┘

  > See all programs (3)
```

Simple, before watching (French):

```
Mon ordinateur
Voyez quels programmes de cet ordinateur utilisent Internet.

[ Connexions ] [ Wi-Fi ] [ Trafic ]

  Vestige peut regarder, en direct, quels programmes parlent à Internet,
  vers quels pays, et combien de données passent.
  Rien n’est lu avant que vous cliquiez. Rien ne quitte l’ordinateur.

  [ Commencer à regarder ]
```

Advanced, Linux (English):

```
  ● Watching · 4 min 12 s        Every 2 s ▾                 [ Stop ]
  This computer: ↓ 1.2 MB/s  ↑ 48 kB/s   (TCP and UDP, all programs)

  Search [__________]  Tag [All ▾]  Country [All ▾]  Sort [Activity ▾]

  Program            Now ↓     Now ↑    Session    Servers  Countries     Tag
  ─────────────────────────────────────────────────────────────────────────────
  ▾ firefox          820 kB/s  12 kB/s  96.4 MB    14       CA, US, NL    Known
     ▁▂▅█▇▅▃▂▁▁▂▃▅▇█▆▄▂  (bytes per second, last 5 min, TCP only)
     Address           Country  Operator        Port  Proto  In       Out     First seen
     192.0.2.10        CA       Example Net     443   TCP    80.1 MB  1.2 MB  14:02
     198.51.100.7      US       Sample Hosting  443   UDP    —        —       14:03
  ▸ syncthing        40 kB/s   30 kB/s  6.1 MB     3        DE            Known
  ▸ unknown-tool     0 B/s     2 kB/s   120 kB     1        NL            Take a look
```

Advanced, Windows (French): the "Maintenant" columns become an activity column.

```
  Programme          Activité    Connexions  Serveurs  Pays          Étiquette
  firefox.exe        Occupé      22          14        CA, US, NL    Connu
     (nombre de connexions ouvertes, 5 dernières minutes)
  Windows ne donne pas les données par programme sans droits d’administrateur.
```

## 7. Wording (English / French)

| Id (planned) | English | French |
|---|---|---|
| `traffic-tab` | Traffic | Trafic |
| `traffic-intro` | Vestige can watch, live, which programs talk to the internet, to which countries, and how much data goes through. | Vestige peut regarder, en direct, quels programmes parlent à Internet, vers quels pays, et combien de données passent. |
| `traffic-nothing-read` | Nothing is read before you click. Nothing leaves this computer. | Rien n’est lu avant que vous cliquiez. Rien ne quitte l’ordinateur. |
| `traffic-start` | Start watching | Commencer à regarder |
| `traffic-stop` | Stop | Arrêter |
| `traffic-watching` | Watching · { $time } | En cours · { $time } |
| `traffic-topbar` | Watching traffic | Trafic en cours d’observation |
| `traffic-programs-now` | { $count -> [one] { $count } program is [other] { $count } programs are } using the internet right now. | { $count -> [one] { $count } programme utilise [other] { $count } programmes utilisent } Internet en ce moment. |
| `traffic-total` | About { $in } received and { $out } sent since you started watching. | Environ { $in } reçus et { $out } envoyés depuis le début. |
| `traffic-worth-a-look` | Worth a look | À regarder |
| `traffic-nothing-to-look` | Nothing worth a look right now. | Rien à regarder pour l’instant. |
| `traffic-see-all` | See all programs ({ $count }) | Voir tous les programmes ({ $count }) |
| `traffic-quiet` / `-active` / `-busy` | Quiet / Active / Busy | Calme / Actif / Occupé |
| `traffic-first-time` | First time Vestige sees this program on the internet. | Première fois que Vestige voit ce programme sur Internet. |
| `traffic-stopped-time` | Watching stopped after 60 minutes. | L’observation s’est arrêtée après 60 minutes. |
| `traffic-tcp-only` | Data counts TCP only. Video calls and some browser traffic use UDP and are not counted per program. | Les données comptent le TCP seulement. Les appels vidéo et une partie du trafic des navigateurs passent par UDP et ne sont pas comptés par programme. |
| `traffic-windows-no-bytes` | Windows does not give data per program without administrator rights. Vestige shows activity instead. | Windows ne donne pas les données par programme sans droits d’administrateur. Vestige montre l’activité à la place. |
| `traffic-linux-other-users` | Programs of other users and system services show without a name. | Les programmes des autres comptes et des services du système s’affichent sans nom. |
| `traffic-approximate` | Approximate, never proof. | Approximatif, jamais une preuve. |

All Simple texts go through the readability test (sentences of 20 words at most, LIX limits)
and the French typography test. Activity words always come with a shape, never colour alone.

## 8. Accessibility

- Start and Stop are real buttons; Stop gets focus when watching starts, Start when it stops.
- The live summary sentence is in a polite live region, updated **at most every 10 s** so a
  screen reader is not flooded; the table itself is not a live region.
- The timeline has a text equivalent ("Busiest minute: 14:03, about 4 MB") and is
  `aria-hidden` itself.
- Reduced motion: no animation, values update in place.
- Keyboard: rows open with Enter/Space; filters keep focus; visible focus in both themes.

## 9. Tests planned

- **Core (pure, `vestige-core::traffic`):** byte deltas from counter readings (counter reset
  or reused connection → no negative numbers), per-program sums, the "sending now" rate, the
  activity word thresholds, the "worth a look" rule (reuses My computer's tags), caps and
  ring-buffer eviction, the 60-minute stop, summary sentences through the `Explainer`.
- **Platform parsers:** Linux `tcp_info` messages built in the test (no live socket), the
  `/sys/class/net` reader on a fake folder; Windows adapter totals behind the platform
  interface with a fake.
- **Rules (guard tests):** nothing reads before a `UserAsked` proof (counted reads, like
  `my_computer_reads_nothing_until_asked`); watching stops when leaving the page and on demo
  mode; this feature makes no network request (Requests sent unchanged, egress allowlist
  unchanged); no traffic data in exports, history, PDF or logs (log capture test);
  saving off by default and removed by "Delete all my data".
- **Flow test:** start, sample with a fake source, stop, everything cleared.
- **Translations and readability:** every new text in both languages, plurals with 0 in
  French, readability and typography tests.
- **Measured, not unit-tested:** CPU while watching for 10 minutes on Windows and in the
  Ubuntu VM; `cargo xtask netcheck` (no new connection); native checklist items for both
  systems.

## 10. Build phases (owner's order, 2026-12-05)

1. **Spikes.** Windows attributed usage: done, not usable (section 1.1). Linux `sock_diag`:
   a spike command for the owner's VM session, not waited for.
2. **Live list, both systems:** Start/Stop, the Watching indicator, sampling every 2 s, the
   per-program list with servers, countries and operators, the Simple summary and "worth a
   look", the Advanced table with search, sort and filter and the per-server detail, the
   computer's total (busiest network adapter).
3. **Linux bytes** through `sock_diag`, fully tested on fake data, marked "not yet confirmed on
   a real Linux machine" until the owner's VM session.
4. **Windows activity timeline** (the spike ruled out per-program totals) and the **read-only
   firewall view** (section 12).
   **Stop for the owner's review.**
5. **Opt-ins** (after review): daily summary saving with retention, "first time on the
   internet" memory. **Built 2026-12-06** (section 3; "Past days" card on the Traffic tab).
6. **Expert mode** (after review, own dependency review and the owner's approval): section 13.
   **Built 2026-12-06** (section 13.2): detection, opt-in, run-time loading, own parsers.

## 11. Questions for the owner (answered 2026-12-05)

1. Use the netlink crates already in `Cargo.lock` (exact versions above) directly on Linux for
   TCP byte counters?
2. Turn on `sysinfo`'s `network` feature (same version) for the live computer total on Windows?
3. Windows without admin cannot give live bytes per program: accept "activity" (connections
   over time) on Windows, with the note, rather than asking for admin rights?
4. Automatic stop after 60 minutes: right length?
5. "First time on the internet": session-only by default, with saving program names as the
   opt-in, as above?
6. Reverse DNS: leave it out entirely for now (recommended), or design the opt-in later?

Answers: 1) yes, at those exact versions, Linux only; 2) yes, if `cargo tree` shows no new
crate; 3) yes, "activity" on Windows, never ask for admin rights; 4) 60 minutes, with
"start again"; 5) session-only by default, saving program names as an opt-in (phase 5);
6) no reverse DNS.

Sources read for section 1 (2026-12-05): Microsoft Learn pages for `SetPerTcpConnectionEStats`,
`GetPerTcpConnectionEStats`, `TCP_ESTATS_DATA_ROD_v0` and
`ConnectionProfile.GetAttributedNetworkUsageAsync`; Microsoft's "Old New Thing" post on
attributed network usage (2021-05-21); the `sock_diag(7)` manual page; the kernel commit that
added `tcpi_bytes_acked` / `tcpi_bytes_received`; the source of `netlink-packet-sock-diag`
0.4.2 and `netstat2` 0.11.2 in the local Cargo registry.

## 12. Firewall view (read-only)

A fourth tab on My computer: **Connections · Wi-Fi · Traffic · Firewall**. Same rule as the
rest of the page: nothing is read before the person clicks "Look at my firewall". Nothing is
ever changed: no rule is added, removed, turned on or off, and the page says so.

What each system gives without admin rights:

| | Source | Without admin? | Shown |
|---|---|---|---|
| Windows: on/off per network type (domain, private, public), default for incoming and outgoing | registry `…\SharedAccess\Parameters\FirewallPolicy\{Domain,Standard,Public}Profile` | **Yes** (checked on 2026-12-05: readable by a standard user) | "Your firewall is on for every type of network." |
| Windows: rules | registry `…\FirewallPolicy\FirewallRules` (one text value per rule: action, direction, protocol, ports, program, profiles, active) | **Yes** (checked: readable) | Programs allowed to receive connections from other devices, ports, network types. Group-policy rules (`HKLM\SOFTWARE\Policies\…`) are added when present. Rule names that point into system files (`@…dll,-123`) cannot be resolved without `unsafe`, so the program's file name is shown instead. |
| Linux: ufw | `/etc/ufw/ufw.conf` (`ENABLED=`) | **Yes** | On or off. Its rules (`/etc/ufw/user.rules`) are readable only by root: the page says so. |
| Linux: firewalld | `/etc/firewalld/firewalld.conf` (default zone), zone files | **Mostly** | Default zone and the services and ports it allows, when the files are readable. |
| Linux: nftables | `/etc/nftables.conf`, the service's start link | **Partly** | Whether a configuration exists and starts with the system. The live rules need admin rights: the page says so. |

The Windows reader uses `windows-registry` (approved and built 2026-12-06, section 2). Simple view: one sentence
on the state ("Your firewall is on." / "Your firewall is off for public networks.") and, when
some programs may receive connections from other devices, "N programs may receive connections
from other devices." with the list folded. Advanced: the profiles table, the rule list with
search and filters (direction, action, network type, active), and the honest limits.

Wording: "The firewall decides which connections are allowed. Vestige only reads its settings;
it never changes them." / « Le pare-feu décide quelles connexions sont permises. Vestige lit
seulement ses réglages ; il ne les change jamais. »

## 14. The Dashboard (built 2026-12-11)

My computer opens on **Dashboard** (the Traffic view, redesigned; ideas from network monitors
in general, no code or look copied). Nothing changed in what is read: watching starts only
from a click, lives in memory and sends nothing.

- **Top bar**: Start or Stop, time watching, the first plain line of the Explainer, and
  "Detail level: Basic" or "Detailed" (Detailed only while packet capture really runs).
- **Chart**: the whole computer's data per bar, received above the line and sent below on one
  scale, with words and a text equivalent. It comes from the busiest network adapter on both
  systems, so it is honest on Windows without Npcap too; per program, Windows shows activity.
- **Simple**: the top bar, the chart and Worth a look. **Advanced**: every program with
  filters, Where it goes, Services, What happened, the capture card and Get more detail.
- **Where it goes** (`TrafficView::countries`): every placed server by country, from all
  servers watched (not only the 50 a program row shows); a bundled world map
  (`app/ui/data/world-map.tsv`, Natural Earth 1:110m, public domain) coloured in three steps by
  server count, with the list as its text equivalent.
- **Services** (`TrafficView::services`, `Service::of`): servers grouped by well-known port
  (IANA names); a port says what a server usually offers, not what it did.
- **What happened** (`TrafficView::events`, at most 50, newest first): first time on the
  internet, the first server in a new country, worth a look. What was there at the first
  reading is not new.
- **Get more detail**: what a capture library adds, Npcap's official page through the
  two-step link (id `npcap`), the Linux package commands to copy, and the Settings switch.
  Checks only whether the library file exists (as Settings does).

## 13. Expert mode: packet-level detail (built 2026-12-06)

- **Never bundled, never installed by Vestige.** Vestige only detects a capture library that the
  person installed: Npcap on Windows (its licence forbids redistribution), libpcap on Linux.
  Detection reads whether the library file exists in the system folders; nothing is loaded
  until the opt-in.
- **A separate opt-in**, off by default, in Advanced settings, with a plain notice: "Packet
  capture sees every packet that passes through this computer's network adapter, including
  the names of the sites you visit. Vestige reads only sizes, addresses, ports and DNS names,
  keeps them in memory, and never saves or sends them." Capture usually needs admin rights
  (Npcap's admin-only mode, or capture rights on Linux); Vestige never asks for them itself
  and says how the person can grant them.
- **What it unlocks:** live bytes per program on Windows (by matching packets to the connection
  table), UDP bytes on both systems (video calls, QUIC), and DNS names seen on the wire (from
  the answers the computer already receives, so no new lookup) in place of reverse DNS.
- **What it never does:** no packet contents beyond headers and DNS answers, no saving of
  packets, no export of captures, no capture of other devices' traffic on purpose.
- **Dependencies:** `libloading` =0.9.1 only (owner's choice, section 13.1), with Vestige's own
  parsers.
- **Tests:** see section 13.2.

### 13.1 Capture crates: proposal (2026-12-06; the owner chose `libloading` and own parsers)

Checked in a scratch project outside the repository (nothing added to Vestige's
`Cargo.lock`), with Vestige's `deny.toml`: `cargo deny check` passes (advisories, bans,
licences, sources) and `cargo audit` finds nothing for the versions below.

| Crate | Licence | Last release, activity | `unsafe` | Notes |
|---|---|---|---|---|
| `pcap` =2.5.0 | MIT OR Apache-2.0 | 2026-08-15; regular releases since 2015 (rust-pcap) | about 110 lines inside it; Vestige's own code would stay safe | **Links to the library at build time** (`#[link(name = "wpcap")]` / `"pcap"`): the Windows build needs the Npcap SDK's import library, and the program then does not start without `wpcap.dll` unless it is delay-loaded; on Linux the binary would need `libpcap.so` at start. Its build script loads the build machine's library to read its version. Brings old `errno` 0.2.8, `winapi` 0.3 and `windows-sys` 0.36. |
| `libloading` =0.9.1 | ISC | 2026-11-13; very widely used | about 70 lines inside it | Opens the library **at run time**, only after the opt-in, from the exact detected path. Vestige would declare the handful of libpcap functions it needs (open, next packet, filter, close, error text) itself: that is `unsafe` code in Vestige, so it would live in **one new crate** (for example `crates/capture`), the second place allowed `unsafe` after `app/webview2`, each block with a SAFETY comment and a guard test. `libloading` 0.8.9 is already in the lock as a build-only dependency (through `bindgen`). |
| `etherparse` =0.21.1 | MIT OR Apache-2.0 | 2026-11-23 | about 475 lines inside it | Ethernet, IPv4, IPv6, TCP, UDP headers. **Advisory RUSTSEC-2026-0596** (out-of-bounds read in lax IPv6 extension-header parsing) fixed in this version; earlier ones are affected. |
| `simple-dns` =0.13.1 | MIT | 2026-11-16 | none | Reads DNS answers (names seen on the wire, no new lookup). |

Recommendation: **`libloading` in a new `crates/capture` crate** (run-time loading, so Vestige
starts and builds without Npcap or libpcap, no SDK download in CI, nothing loaded before the
opt-in), with **Vestige's own header and DNS-answer parsers** in safe Rust (only lengths,
addresses, ports and DNS answer names are needed, and parsers get fuzz-style tests on fake
packets) instead of `etherparse` and `simple-dns`. Smaller option: `pcap` keeps all `unsafe`
outside Vestige but needs the SDK at build time, a delay-load linker setting on Windows and a
hard libpcap dependency on Linux. Either way: capture usually needs admin rights (Npcap's
admin-only mode, or `CAP_NET_RAW` on Linux); Vestige never asks for them itself.

### 13.2 What was built (2026-12-06)

Owner's rules: `unsafe` only in `crates/capture`, as small as possible, each block commented;
the library loaded only after the opt-in, from the standard install path, unloaded when
capture stops; metadata only; parsers that reject malformed input without panicking.

- **Crate `vestige-capture`.** `src/pcap.rs` is the only file with `unsafe`: 8 blocks at most
  (guard), of which 7 compile on each system: loading (Windows or Linux), reading six function
  addresses, listing adapters, opening one, reading a packet, closing. Each has a `// SAFETY:`
  comment; the crate denies `unsafe` by default and `undocumented_unsafe_blocks`. `packet.rs`,
  `dns.rs`, `tally.rs` and `recorded.rs` start with `#![forbid(unsafe_code)]`. Guards
  `unsafe_code_is_forbidden_everywhere_but_the_two_approved_files` (with a text scan of every
  `.rs` file) and `capture_loads_the_library_only_after_the_opt_in_while_watching`.
- **Loading.** `vestige_connections::capture::library()` finds the file: Windows
  `<Windows folder>\System32\Npcap\wpcap.dll`, with the Windows folder read from the registry
  (not from the `SystemRoot` variable); Linux `libpcap.so.1` or `.so.0.8` in the system library
  folders. `vestige_capture::run` loads it only if the path is absolute, an existing file and
  one of those names; Windows loads it with the DLL's own folder and System32 as the only
  search places (Npcap's `Packet.dll` sits beside `wpcap.dll`), never the current folder or
  `PATH`. It runs only while watching Traffic with the opt-in on, never in demo mode. Every way
  watching ends (Stop, leaving, demo mode, Delete all, the time limit, a failed reading) tells
  it to stop; a read waits at most 0.5 s; it then closes the capture and unloads the library.
- **What is read.** One adapter on Windows (the first connected one with an IPv4 address that
  is not loopback); `any` on Linux. Not promiscuous. The library keeps at most 600 bytes of a
  packet (headers and a usual DNS answer); Vestige reads the link, IP, TCP and UDP headers,
  and the payload of UDP packets from port 53 only. Out of them come bytes per TCP connection
  (matched to the connection table by this computer's port and the server's address and
  port), totals (UDP included), and names from DNS answers (the name asked for, plain host
  names only). Limits: 20,000 connections, 4,000 names. Memory only; nothing written, logged
  or sent. The library's error text is never shown or logged (it can name the adapter).
- **What it adds.** Windows: bytes per program and per server while capture runs. Both: a name
  next to each server, and an Advanced "Packet capture" card (state, packets, bytes, names).
  Simple says only "Packet capture is on (expert mode)".
- **Honest notes in the app.** Capture usually needs admin rights; with Npcap the install
  option "Restrict Npcap driver's access to Administrators only" decides it, and Vestige never
  asks for them; a failed open says so. Names come from DNS answers and can be wrong (DNS over
  HTTPS hides them). Windows: one adapter.
- **Tests.** Parsers: every link type, VLAN tags, every truncation of real frames, oversized
  and inconsistent lengths, IPv6 extension chains, 200,000 random frames and 50,000 changed
  real frames (own xorshift generator, no new dependency). DNS: compression loops, forward
  pointers, chains over 16 jumps, names over 253 characters, odd characters, every
  truncation, 100,000 random messages. Counters: direction, limits, names only from answers
  received, the demo through the real parsers into the Watch. Loader: adapter choice,
  `sockaddr` reading, a missing library, path checks. Flow test
  `capture_runs_only_with_the_opt_in_while_watching_and_keeps_counts_only` (a fake capture
  source, never a library). Demo mode feeds made-up packets (documentation addresses,
  `example.*` names) through the same parsers, so the real window shows every part.
- **Not verified:** the real library was never loaded (Npcap is not installed on the
  development computer; the real window was tested with made-up packets in demo mode).
  Loading libpcap is on the Linux VM session list.
