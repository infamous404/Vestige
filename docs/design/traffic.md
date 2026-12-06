# Traffic (My computer): design

Status: **design only, waiting for the owner's review.** No code yet.

Goal: show in plain words **which programs talk to the internet, to where, and how much**,
live, **without packet capture**, without admin rights and without a new system driver.

Clean-room: Vestige's own design and code. Sniffnet and GlassWire were looked at as ideas only
(a live list per program, a small graph, "first time on the internet"); no code, layout, text,
icons or names are taken from them.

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

### What both lose, and how we say it

- **QUIC / HTTP/3** (browsers, video) runs over UDP: shown as a connection where the system
  reports a remote address, never with bytes. Browsers will often look smaller than they are.
- Traffic inside a VPN tunnel: the program talks to the VPN, the VPN program carries the bytes.
- Short connections that open and close between two samples (1–2 s) can be missed.
- Every number is labelled: "about", "TCP only", "since you started watching".

## 2. Dependencies and `unsafe`

No `unsafe` in Vestige code. No new system driver, no capture library.

| Need | Option | Status |
|---|---|---|
| Linux TCP bytes | `netlink-packet-sock-diag` =0.4.2, `netlink-sys` =0.8.8, `netlink-packet-core` =0.7.0, `netlink-packet-utils` =0.5.2 | **Ask the owner.** Already in `Cargo.lock` at these exact versions (they come with `netstat2` for Linux, which Vestige builds only on Windows), so `cargo deny` and `cargo audit` already cover them. Using them directly makes them part of the Linux build. `netlink-packet-sock-diag` decodes `tcp_info` (bytes fields checked in its source) and has no `unsafe`; `netlink-sys` holds the socket calls (its `unsafe` stays inside it, like `netstat2` on Windows). Alternative: build `netstat2` on Linux too, but it does not return the byte counters. |
| Computer total, Windows | `sysinfo` `network` feature (same =0.40.1) | **Ask the owner.** Feature only, no new crate expected; confirm with `cargo tree` before. Alternative: WinRT `GetNetworkUsageAsync` (by period, not live). |
| Per-program "used today", Windows | `windows` 0.62, features already enabled | **Spike first**, no new dependency. |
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

- One sample every **2 s** (1 s in Advanced if the user chooses it); a sample is one connection
  table read, one byte-counter read (Linux netlink dump; Windows adapter counters) and DB-IP
  lookups only for addresses not seen yet (cached for the session).
- Work happens on a background thread in the backend; the window polls a change counter (the
  pattern already used by Clean a file) and fetches only when something changed.
- Caps: **30 minutes** of per-program history at 2 s (900 points × at most 200 programs),
  **2,000** distinct servers per session, oldest dropped first; a note says when a cap is hit.
- Target: under **1 % of one CPU core** on average while watching, measured on both systems
  (phase 1 exit check).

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

## 10. Build phases (after approval, one at a time with a review after each)

1. **Spikes (throwaway code, not merged):** Linux `sock_diag` as an ordinary user in the
   Ubuntu VM (do other users' sockets come with `tcp_info`?); Windows
   `GetAttributedNetworkUsageAsync` unpackaged, no admin, and its freshness. Report findings;
   the design is updated before phase 2.
2. **Live list without bytes, both systems:** Start/Stop, indicator, sampling, per-program
   list with servers, countries, operators, new connections; Simple summary and "worth a
   look"; Advanced table and per-server detail; computer total (needs the `sysinfo` feature on
   Windows).
3. **Bytes on Linux:** `sock_diag` TCP counters per connection and program, rates, timeline;
   the honest notes.
4. **Windows per-program totals** only if the phase 1 spike works ("used today"), otherwise
   the activity timeline only.
5. **Opt-ins:** daily summary saving with retention, "first time on the internet" memory.
6. **Later, design only, never bundled:** packet-level detail through a **user-installed**
   Npcap (Windows) or libpcap (Linux): Vestige would detect it, never install or ship it
   (Npcap's licence forbids redistribution), and use it only after a separate opt-in that
   explains capture needs admin rights and sees packet contents. It would give live bytes per
   program on Windows, UDP bytes, and DNS names seen on the wire (instead of reverse DNS).
   Needs its own design, dependency review and the owner's approval.

## 11. Questions for the owner

1. Use the netlink crates already in `Cargo.lock` (exact versions above) directly on Linux for
   TCP byte counters?
2. Turn on `sysinfo`'s `network` feature (same version) for the live computer total on Windows?
3. Windows without admin cannot give live bytes per program: accept "activity" (connections
   over time) on Windows, with the note, rather than asking for admin rights?
4. Automatic stop after 60 minutes: right length?
5. "First time on the internet": session-only by default, with saving program names as the
   opt-in, as above?
6. Reverse DNS: leave it out entirely for now (recommended), or design the opt-in later?

Sources read for section 1 (2026-12-05): Microsoft Learn pages for `SetPerTcpConnectionEStats`,
`GetPerTcpConnectionEStats`, `TCP_ESTATS_DATA_ROD_v0` and
`ConnectionProfile.GetAttributedNetworkUsageAsync`; Microsoft's "Old New Thing" post on
attributed network usage (2021-05-21); the `sock_diag(7)` manual page; the kernel commit that
added `tcpi_bytes_acked` / `tcpi_bytes_received`; the source of `netlink-packet-sock-diag`
0.4.2 and `netstat2` 0.11.2 in the local Cargo registry.
