# Principles

*[Version française](PRINCIPLES.fr.md)*

What Vestige is for, and the promises every change has to keep.

## Who it is for

Vestige helps anyone understand and reduce their digital exposure: a child, an older person who
is not technical, or a security professional.

- **Simple mode**: few words, one clear next step, nothing scary unless it is real.
- **Advanced mode**: full detail and control.

## Promises

1. **Your own data only.** Vestige checks you, never other people. One profile per install, at
   most 10 email addresses and 10 usernames. No bulk, batch or multi-person lookups, ever.
2. **Everything stays on your computer.** No account, no telemetry, no analytics, no crash
   reports, no update pings. Your data is encrypted on disk, and its key is kept in your
   system's keychain, never in a file.
3. **Nothing leaves without you asking.** A lookup happens only when you press a button. Every
   connection Vestige makes is listed on the Requests sent page and in `docs/egress.md`. Offline mode
   blocks them all.
4. **We claim only what we measured.** If something was not tested or measured, the docs say so.
   Vestige uses Microsoft's WebView2 on Windows, so it never claims "no Microsoft".
5. **Every number is explained.** The risk score shows how many points each finding adds. No
   hidden formula, no AI deciding anything.
6. **Free forever, open source.** Apache-2.0. No paid service, no affiliate link, no sponsor.
7. **Windows and Linux, French and English.** Every core feature works on both systems and in
   both languages.
8. **Quality over quantity.** A feature ships only when it is tested, translated and explained.

## What this means for a change

- Fake data only in tests, examples and screenshots (`example.com`, made-up names).
- Nothing about a contributor or their computer in the repository or a build.
- A new network host, dependency or `unsafe` block is a decision for the maintainer, asked first.
- When in doubt, choose the option that sends less, stores less and claims less.
