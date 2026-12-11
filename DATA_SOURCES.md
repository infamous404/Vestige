# Data sources

Short list; details, versions, checksums and how to refresh each one are in
[docs/data-sources.md](docs/data-sources.md) and [docs/providers.md](docs/providers.md).

| Source | Used for | How | Licence or terms |
|---|---|---|---|
| [XposedOrNot](https://xposedornot.com) | Leaks of your email addresses | Online, when you press Check on Home | Their terms: attribution required; commercial use of their data needs their licence |
| [Pwned Passwords](https://haveibeenpwned.com/Passwords) | Whether a password you check on the Password maker has leaked | Online, k-anonymity (5-character prefix of the SHA-1 fingerprint) | Their terms |
| [WhatsMyName](https://github.com/WebBreacher/WhatsMyName) | The list of sites for username checks | Bundled, final dataset of 2026-11-09, unmodified | CC BY-SA 4.0 |
| [libphonenumber](https://github.com/google/libphonenumber) | What your own phone number reveals (Home) | Bundled, offline, release 9.0.44, unmodified | Apache-2.0; Canada's province and territory names in French from Government of Canada reference data (Open Government Licence – Canada) |
| [DB-IP Lite](https://db-ip.com) | Country and network operator on My computer (Connections, Traffic) | Bundled, offline, edition 2026-11, unmodified | CC BY 4.0; part of the data from [GeoNames](https://www.geonames.org), CC BY 3.0 |
| [Natural Earth](https://www.naturalearthdata.com) | The world map of "Where it goes" (My computer, Dashboard) | Bundled, offline: 1:110m countries, simplified into `app/ui/data/world-map.tsv` | Public domain |
| Remediation cards | Steps in the action plan | Bundled, written from each platform's official help pages | Vestige's own text (Apache-2.0), sources cited per card |
| Best-practices and known-programs lists | Learn, My computer (Connections) | Bundled, each entry with an official source and a check date | Vestige's own text (Apache-2.0) |

Country and network data are approximate, never proof. Username results are approximate, never
proof. Npcap and libpcap are not bundled: expert mode uses the copy the person installed
(Npcap's licence does not allow redistributing it).
