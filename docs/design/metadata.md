# Clean a file (metadata): design

Status: **phases 1, 2 and 3 built** (2026-11-30, 2026-12-02): JPEG, PNG, WebP, PDF, docx,
xlsx, pptx, odt, ods, odp, HEIC, MP4, MOV. Owner's decisions, which replace the questions in
section 10:

- **Phase 3** (2026-12-02): MP4 and MOV are read box by box (never whole; up to 32 GiB) and
  cleaned in place: `udta` and `meta` (GPS `©xyz` and Apple's location key, make, model,
  software, names) and XMP become `free` boxes of the same size, all zeros; creation and
  modification times in `mvhd`, `tkhd` and `mdhd` become zero ("unknown"); extra top-level
  `uuid` blocks are shown and removed (Windows' own video encoder writes its version number in
  one). Timed metadata tracks (`meta`, `camm` handlers: some cameras record their path there)
  sit in the video data: shown, not removed. **HEIC**: the Exif and XMP items are blanked in
  place (an empty TIFF block; an empty XMP packet padded with spaces); every box, item and
  offset stays. Tested before enabling it: a HEIC made by Windows' own HEIF encoder (made-up
  pixels and details), cleaned by Vestige, decodes with identical pixels through Windows'
  imaging (the decoder Photos, Paint and Explorer use) and opens in the Photos app; an MP4
  and a MOV made by Windows' own video encoder (2 s of one colour) play to the end in Photos
  after cleaning and decode with the same duration and frame size. **Not verified**: Linux
  viewers (`libheif`, GStreamer), native checklist A31.
- **Tracked changes** (2026-12-02): kept, but every author becomes "Author" / « Auteur » (the
  copy's language) and every date is removed (Word: `w:date`, `w16du:dateUtc`; ODF requires a
  date, so it gets a fixed `1970-01-01T00:00:00`). The page says so.

- `lopdf` =0.47.0 (default features off), `quick-xml` =0.42.0 (0.41+ is patched for
  RUSTSEC-2026-0194/0195) and `tauri-plugin-dialog` =2.8.4 approved; `cargo deny` and `cargo
  audit` passed with no new warning. New crates: aes 0.9.4, block-padding 0.4.2,
  brotli-decompressor 5.0.3, cbc 0.2.1, cipher 0.5.2, cpubits 0.1.1, ecb 0.2.1, inout 0.2.6,
  lopdf 0.47.0, md-5 0.11.0, rangemap 1.9.0, stringprep 0.1.5, unicode-normalization 0.1.26,
  unicode-properties 0.1.5, weezl 0.2.1 (PDF); rfd 0.17.2, tauri-plugin 2.7.2,
  tauri-plugin-dialog 2.8.4, tauri-plugin-fs 2.7.1 (dialog). `flate2` used directly (already
  shipped).
- **No `zip` crate**: our own reader and writer (`crates/clean/src/zip.rs`), tested against
  path traversal, duplicates, ZIP bombs, huge declared sizes, ZIP64, encryption, wrong CRCs and
  truncated archives.
- **"Choose files"** / « Choisir des fichiers »: the system dialog, opened from Rust
  (`clean_choose`); the window still has no Tauri permission.
- **Copy names translated**: `-clean` / `-nettoye` (no accents), then `-2`, `-3`...
- **ODF yes** (phase 2), **MP4/MOV yes** (phase 3).
- **Windows "downloaded from"**: the page shows the web addresses (`HostUrl`, `ReferrerUrl`);
  the clean copy **keeps** the `Zone.Identifier` stream with `ZoneId` only, so Windows and Office
  still warn before opening it, and drops the addresses (tested on NTFS).

How files arrive: a drop on the window (Tauri's drag-and-drop event, handled in Rust; counted
only while the page is open) or "Choose files". The window gets file names, findings and
results; it names a file by id, never by path. The page asks the backend for the list every
0.8 s while it is open (files dropped on the window arrive in the backend).

Goal: show what a file reveals about you, in plain words, then write a **new clean copy** next to
it, losslessly, and prove the copy is clean by reading it again. Everything happens on this
computer: no upload, no network, nothing in the Network ledger. Windows and Linux, French and
English, Simple and Advanced.

This is roadmap step 3. It gets its own page in the sidebar slot already reserved for it
(`docs/design/ui-v3.md`: Tools → **Clean a file** / **Nettoyer un fichier**), not a place on Home.

## 1. Formats

Order of work, with the cleaning method for each. "In place" means the file's structure is kept
and only metadata bytes are dropped or blanked; image and video data are never decoded or
re-encoded.

| # | Format | What can hide in it | Clean method | Phase |
|---|---|---|---|---|
| 1 | **JPEG** (`.jpg`, `.jpeg`) | Exif (camera, dates, GPS, serial numbers, software), Exif thumbnail (a second small JPEG, which can carry its **own** Exif and GPS), XMP (edit history, GPS, author), IPTC/Photoshop (author, caption, keywords, location), comments (`COM`), maker notes | Copy the file segment by segment; drop `APP1` (Exif, XMP), `APP13` (IPTC/Photoshop), `COM`, `APP3`–`APP15` except `APP14` (Adobe colour transform, needed to decode some files). Keep `APP0` (JFIF) and `APP2` ICC colour profile (see limits). The image data after `SOS` is copied byte for byte. | 1 |
| 2 | **PNG** | `tEXt`, `zTXt`, `iTXt` (author, software, comments; XMP lives in an `iTXt` named `XML:com.adobe.xmp`), `eXIf` (Exif with GPS), `tIME` (last change) | Copy chunk by chunk; drop those chunks; keep image chunks, `PLTE`, `tRNS`, colour chunks (`gAMA`, `cHRM`, `sRGB`, `iCCP`), `pHYs`. CRC of every kept chunk is checked on read. | 1 |
| 3 | **WebP** | `EXIF`, `XMP ` chunks | Copy RIFF chunks; drop `EXIF` and `XMP `; clear their two flags in `VP8X`; fix the RIFF size. Image chunks copied byte for byte. | 1 |
| 4 | **HEIC / HEIF** (`.heic`, `.heif`, phones) | Exif and XMP stored as "items" in the `meta` box | Read the ISO base media boxes; **blank in place**: the Exif and XMP item bytes are overwritten with zeros, so every offset in the file stays valid; their item names are kept. Feasible without a library. Before shipping it: test that the cleaned copy still opens in the Windows Photos app and on Linux (`libheif` viewers). If not, HEIC stays "show only". | 3 |
| 5 | **PDF** | Document information (`/Info`: author, creator, producer, dates, title, keywords), XMP `/Metadata` streams (in the catalog **and** on pages, images, fonts), **older versions** (incremental updates keep every earlier revision in the file), embedded files, annotations and comments, JavaScript, form data, the original file IDs | Load, remove `/Info`, every `/Metadata` stream, the document `/ID` (regenerated), `/PieceInfo`; **write a completely new file** (no incremental update), keeping only the objects the pages still use, so older versions are gone. Embedded files, annotations and forms are **listed, not removed** (removing them changes the document; see limits). Encrypted PDFs: refused with a clear message. Needs a library (section 2). | 2 |
| 6 | **Office** (`.docx`, `.xlsx`, `.pptx`) | `docProps/core.xml` (author, last saved by, dates, title, subject, keywords, revision), `docProps/app.xml` (company, manager, template, application and version, total editing time), `docProps/custom.xml`, comments and their authors, people list (`people.xml`), tracked changes and their authors, document thumbnail, images inside (each with its own Exif), editing session ids (`rsid`) | Read the ZIP, write a new ZIP: `core.xml` replaced by an empty minimal one, `app.xml` without company, manager, template and time, `custom.xml` and the thumbnail removed (with their relationships and content-type entries), comments and `people.xml` removed **with their markers in the text**, `rsid` attributes removed, every image inside cleaned with the image cleaner. **Tracked changes are not accepted or rejected for you**: that changes the text; the page says "Accept or reject the tracked changes in Word first" and shows how many there are. | 2 |
| 7 | **OpenDocument** (`.odt`, `.ods`, `.odp`, proposed) | `meta.xml` (author, dates, editing cycles, generator), thumbnail, images inside, tracked changes, annotations | Same ZIP code: `meta.xml` minimal, thumbnail removed (manifest updated), images cleaned, annotations removed with their markers; tracked changes listed only. Cheap once Office works. | 2 |
| 8 | **MP4 / MOV** (proposed: phone videos) | `udta` / `meta` boxes: GPS (`©xyz`), device make and model, software, dates, sometimes the owner's name | Rename those boxes to `free` and zero their content **in place** (the format's own way to discard a box), so the video data and every offset stay untouched. Creation dates in `mvhd`/`tkhd` set to zero. | 3 |

Not proposed now: TIFF and camera RAW (huge variety, maker notes), audio (MP3 ID3, FLAC), GIF
(rarely carries personal data), SVG (text, can be edited by hand). Worth a later look:
**MP3/FLAC tags** (artist name in self-made recordings).

**Windows "Mark of the Web" (proposed, Advanced):** a file downloaded in a browser carries a
hidden `Zone.Identifier` stream with the **web address it came from**. Std Rust can read it
(open `file:Zone.Identifier`). The clean copy is a new file and never carries it. Show it as
"Downloaded from: a web address (shown in Advanced)" and note that the copy does not keep it.
Linux has no equivalent in the file itself.

## 2. Libraries: build ourselves, or a reviewed crate

| Part | Choice | Why |
|---|---|---|
| JPEG, PNG, WebP containers | **Our own code**, from the specs (JPEG ITU T.81 / JFIF, PNG ISO 15948, WebP RIFF container) | Simple, well-defined containers; we only copy or drop segments, never decode images. |
| Exif/TIFF reader (to show the fields) | **Our own code**, bounded (TIFF 6.0 IFDs, Exif 2.32 tags, GPS IFD, IFD1 thumbnail) | About 300 lines with strict limits (offsets checked, no loops between IFDs, at most 1,000 entries). `kamadak-exif` (BSD-2-Clause, 58 kB, one dependency) would also do; it had one advisory (RUSTSEC-2021-0143, fixed). Not needed. |
| XMP reader (to show) | **Our own code**: a small, bounded XML text reader for the few XMP properties we show; everything else listed raw in Advanced | We never edit XMP, we drop it whole. |
| PNG CRC-32 | **Our own** (table-driven, 20 lines) | Avoids a direct dependency. |
| Compressed PNG text (`zTXt`, `iTXt`) and ZIP entries | **`flate2`** 1.1.11, **already shipped** in the app (through `krilla`, the PDF export) | Using it directly adds **no new crate**; it still needs your OK as a direct dependency. |
| ZIP (Office, ODF) | **Our own reader and writer** (PKWARE APPNOTE: local headers, central directory, deflate through `flate2`), **no ZIP64**, never extracting to disk | The `zip` crate (MIT, 9.9.0, 264 kB) had 9 RustSec advisories in 2026, mostly in extraction to disk (paths, symlinks); we never extract, but owning the small part we need is safer and adds nothing. Limits: 5,000 entries, 200 MB uncompressed per entry, ratio check against ZIP bombs. |
| XML inside Office and ODF (remove comment markers, `rsid`) | **`quick-xml` 0.42.0** (MIT, 233 kB, one dependency: `memchr`), streaming reader and writer, default features off | Editing the text parts safely needs a real XML tokenizer. Two 2026 advisories (RUSTSEC-2026-0194, -0195: slow duplicate-attribute check, namespace allocation); we would pin a version that is not affected and use the plain reader, not `NsReader`. Version 0.41 is already in `Cargo.lock` (another crate's). **Needs your approval.** |
| PDF | **`lopdf` 0.47.0** (MIT, 351 kB, 34 M downloads), default features off (no `rayon`, no `chrono`) | Writing a correct PDF rewriter ourselves (object streams, xref streams, filters) is too big and too risky for this step. It loads the whole document, lets us remove `/Info` and `/Metadata`, and saves a fresh file. One past advisory (RUSTSEC-2026-0187, stack overflow on deeply nested objects, fixed in 0.42). It brings about 19 crates (encryption and hash crates, `nom`, `brotli-decompressor`, `rand`...). The exact new-crate list, `cargo deny` and `cargo audit` come at approval time. **Needs your approval.** Without it: PDF is "show only". |
| HEIC, MP4/MOV boxes | **Our own** box reader (ISO/IEC 14496-12) | Only boxes and item locations; in-place blanking. |
| File picker ("Choose files") | **Not now.** Drag and drop uses Tauri's own window event (the paths reach Rust; the page only gets file names), so no plugin is needed. A "Choose files" button would need `tauri-plugin-dialog` (official, new dependency): proposed only. | Keeps the window's no-plugin rule. |

New dependencies to approve, in short: **`lopdf`** (PDF), **`quick-xml`** (Office/ODF text
parts), **`flate2` as a direct dependency** (already shipped). Images need none.

## 3. What the page shows

### Fields, in plain words

Every finding belongs to one group; Simple shows the group sentence, Advanced the group and every
raw field (tag name, value, where it sits in the file).

| Group | From | Simple sentence (example) | Shown as |
|---|---|---|---|
| Where the photo was taken | Exif GPS, XMP GPS, PNG `eXIf`, video `©xyz` | "This photo says where it was taken." | Latitude and longitude as text (`30.26° N, 40.34° W`), rounded to 2 decimals in Simple, full in Advanced. **Never a map.** |
| When | Exif dates, XMP dates, PNG `tIME`, PDF and Office dates | "It says when it was taken and last changed." | Dates in the local format. |
| Camera or phone | Make, model, lens, **serial numbers**, maker notes | "It names the camera: Pixel 8 (example)." | Serial numbers flagged as "can identify your device". |
| Author and people | Artist, copyright, XMP creator, IPTC by-line, PDF author, Office creator and last saved by, comment authors, people list | "It contains a name: 2 names found." | Names in full **only in Advanced**; Simple counts them. |
| Software and history | Software, creator tool, producer, XMP history, Office application and template, editing time | "It says which programs edited it." | |
| Hidden thumbnail | Exif IFD1, PDF page thumbnails, Office and ODF thumbnails | "It holds a small hidden copy of the image." | Its own GPS and dates listed under it. |
| Comments and tracked changes | JPEG `COM`, PNG text, Office comments, tracked changes, PDF annotations | "It has 3 comments and 5 tracked changes." | |
| Older versions | PDF incremental updates | "It keeps 2 older versions of itself." | |
| Hidden extras | PDF embedded files, JavaScript, form data; Office custom properties | "It contains other hidden content." | Listed, with what Vestige does about each. |
| Where it came from (Windows) | Mark of the Web | "Windows remembers where you downloaded it." | Advanced: the address. |
| Nothing found | | "Nothing personal found in this file." | Still shows what Vestige looked at. |

Display safety: every value is text, length-capped (500 characters, "…"), control characters
removed; nothing in a file is ever rendered as HTML, loaded, or followed (links in XMP or PDFs
are shown as plain text).

### Cleaning

1. The user drops files or a folder (top level only, at most 200 files, no shortcuts or links
   followed; Linux: symbolic links skipped).
2. Each file is read (size caps: 200 MB for images, 500 MB for PDF, Office and video; larger:
   "Too big for Vestige to clean").
3. **Clean** (one button for all, plus one per file in Advanced) writes a **new copy next to the
   original**: `photo.jpg` → `photo-clean.jpg`; if that exists, `photo-clean-2.jpg`. The
   original is never changed. Written to a temporary name in the same folder, flushed, then
   renamed, so a crash never leaves half a file under the final name.
4. The copy is **read again with the same reader**; it must have no finding in the groups
   Vestige removes. If one is left, the copy is deleted and the file shows "Could not clean
   this file safely".
5. **Before / after** per file: each group with "Removed", "Kept" (and why) or "Not removable".
6. Folder not writable: "Vestige cannot write next to this file." (no fallback location).

Never stored: file names, paths and findings live in memory on this page only; leaving the page
clears them. Not in the history, the score, the plan, exports or logs (logs say
`clean_file` and a format, never a name or path). Demo mode: three built-in sample files
(generated, fake GPS on a made-up spot), never the user's files.

## 4. Honest limits, shown on the page

Shown under "What Vestige cannot remove" (both views; Simple shows the first three):

- What you can see: faces, people, house numbers, screens, reflections, text in the picture,
  watermarks and the place itself when it is recognisable.
- Colour profiles (`ICC`) are kept: removing them changes colours; a profile names the device
  maker at most. Advanced lists it.
- PDF: content on the pages, annotations, form data and embedded files are listed, not removed
  (removing them changes the document); text hidden under images or in white; scanned pages are
  pictures and keep what they show. Encrypted PDFs are not cleaned.
- Office and ODF: tracked changes are not accepted or rejected for you; text formatting can still
  hold styles named after people; links in the text stay.
- Images inside PDFs are not cleaned in this step (they rarely carry Exif, but can).
- Thumbnails cached by Windows or the file manager, cloud copies, backups and earlier e-mails of
  the same file are outside Vestige.
- The file's name, and its dates in the file system (the copy gets new ones).
- Formats not listed: "Vestige cannot read this kind of file yet."

## 5. Sketches

Simple, before and after cleaning (one photo, one document):

```
┌ VESTIGE ───────────────────────── Vestige has sent nothing yet. ─ Simple|Advanced ─ FR|EN ┐
│ Home            │  Clean a file                                                           │
│ My plan         │  See what a file hides, then remove it. All on this computer.           │
│ My computer     │  ┌──────────────────────────────────────────────────────────────────┐  │
│ Password maker  │  │        Drop photos or documents here (or a folder)               │  │
│ Clean a file  ◀ │  │        JPEG, PNG, WebP, PDF, Word, Excel, PowerPoint            │  │
│ Learn           │  └──────────────────────────────────────────────────────────────────┘  │
│ Settings        │  ┌ photo-123.jpg ───────────────────────────────────────────────────┐  │
│                 │  │ ▲ This photo says where it was taken.                            │  │
│                 │  │   It names the camera. It holds a small hidden copy.             │  │
│                 │  │   Where: 30.26° N, 40.34° W (text only, no map)                  │  │
│                 │  └──────────────────────────────────────────────────────────────────┘  │
│                 │  ┌ report.docx ─────────────────────────────────────────────────────┐  │
│                 │  │ ▲ It contains a name: 2 names found. 3 comments.                 │  │
│                 │  │   5 tracked changes: accept or reject them in Word first.        │  │
│                 │  └──────────────────────────────────────────────────────────────────┘  │
│                 │  [ Clean 2 files ]  A clean copy is saved next to each file.            │
│                 │  ▸ What Vestige cannot remove                                           │
│                 │                                                                         │
│                 │  After:  ✓ photo-123-clean.jpg   Place, camera, hidden copy removed.    │
│                 │          ✓ report-clean.docx     Names and comments removed.            │
│                 │            Checked again: nothing personal left that Vestige can remove.│
└─────────────────┴─────────────────────────────────────────────────────────────────────────┘
```

Advanced, one file (every raw field, before and after side by side):

```
│  ┌ photo-123.jpg · JPEG · 2.4 MB ───────────────────────────── [ Clean this file ] ┐ │
│  │ Group                 Field                    Before                After      │ │
│  │ Where it was taken    GPSLatitude (Exif)       30.255000 N           Removed    │ │
│  │                       GPSLongitude (Exif)      40.340000 W           Removed    │ │
│  │                       exif:GPSLatitude (XMP)   30,15.3N              Removed    │ │
│  │ Hidden thumbnail      IFD1 JPEG, 160×120       has its own GPS       Removed    │ │
│  │ Camera                Make / Model             ExampleCam / X100     Removed    │ │
│  │                       BodySerialNumber         0000000 (sample)      Removed    │ │
│  │ When                  DateTimeOriginal         2026:06:01 14:03:22   Removed    │ │
│  │ Software              Software                 ExampleEdit 1.0       Removed    │ │
│  │ Colour                ICC profile (APP2)       sRGB IEC61966-2.1     Kept (why) │ │
│  │ Where it came from    Zone.Identifier          https://example.com/… Not copied │ │
│  │ Size: 2.40 MB → 2.37 MB · image data identical (SHA-256 of the scan data shown)  │ │
│  └──────────────────────────────────────────────────────────────────────────────────┘ │
```

## 6. Wording (English / French)

Simple texts go through the readability test; French typography rules apply.

| Key | English | Français |
|---|---|---|
| `simple-nav-clean` | Clean a file | Nettoyer un fichier |
| `page-purpose-clean` | See what a file hides, then remove it. All on this computer. | Voyez ce qu’un fichier cache, puis enlevez-le. Tout se fait sur cet ordinateur. |
| `clean-drop` | Drop photos or documents here, or a folder. | Déposez des photos ou des documents ici, ou un dossier. |
| `clean-formats` | JPEG, PNG, WebP, PDF, Word, Excel, PowerPoint | JPEG, PNG, WebP, PDF, Word, Excel, PowerPoint |
| `clean-nothing-sent` | Files are read on this computer. Nothing is sent. | Les fichiers sont lus sur cet ordinateur. Rien n’est envoyé. |
| `clean-group-place` | This photo says where it was taken. | Cette photo dit où elle a été prise. |
| `clean-group-dates` | It says when it was made and last changed. | Il dit quand il a été créé et modifié. |
| `clean-group-device` | It names the camera or phone. | Il nomme l’appareil photo ou le téléphone. |
| `clean-group-device-serial` | It holds a serial number that can identify your device. | Il contient un numéro de série qui peut identifier votre appareil. |
| `clean-group-people` | It contains names: { $count } found. | Il contient des noms : { $count } trouvés. |
| `clean-group-software` | It says which programs edited it. | Il dit quels programmes l’ont modifié. |
| `clean-group-thumbnail` | It holds a small hidden copy of the image. | Il contient une petite copie cachée de l’image. |
| `clean-group-comments` | It has { $count } comments. | Il contient { $count } commentaires. |
| `clean-group-changes` | It has { $count } tracked changes. Accept or reject them in the program first. | Il contient { $count } modifications suivies. Acceptez-les ou refusez-les d’abord dans le programme. |
| `clean-group-versions` | It keeps { $count } older versions of itself. | Il garde { $count } anciennes versions de lui-même. |
| `clean-group-extras` | It contains other hidden content. | Il contient d’autre contenu caché. |
| `clean-group-download` | Windows remembers where you downloaded it. | Windows se souvient d’où vous l’avez téléchargé. |
| `clean-nothing-found` | Nothing personal found in this file. | Rien de personnel dans ce fichier. |
| `clean-place-text` | Where: { $place } (text only, no map) | Lieu : { $place } (texte seulement, pas de carte) |
| `clean-button` | Clean { $count } files | Nettoyer { $count } fichiers |
| `clean-button-one` | Clean this file | Nettoyer ce fichier |
| `clean-copy-note` | A clean copy is saved next to each file. The original is not changed. | Une copie propre est enregistrée à côté de chaque fichier. L’original ne change pas. |
| `clean-done` | Clean copy saved: { $name } | Copie propre enregistrée : { $name } |
| `clean-verified` | Checked again: nothing left that Vestige can remove. | Vérifié de nouveau : il ne reste rien que Vestige peut enlever. |
| `clean-removed` / `clean-kept` / `clean-not-removable` | Removed / Kept / Cannot be removed | Enlevé / Gardé / Impossible à enlever |
| `clean-failed` | Could not clean this file safely. No copy was saved. | Impossible de nettoyer ce fichier sans risque. Aucune copie n’a été enregistrée. |
| `clean-not-writable` | Vestige cannot write next to this file. | Vestige ne peut pas écrire à côté de ce fichier. |
| `clean-too-big` | This file is too big for Vestige to clean. | Ce fichier est trop gros pour que Vestige le nettoie. |
| `clean-unsupported` | Vestige cannot read this kind of file yet. | Vestige ne peut pas encore lire ce genre de fichier. |
| `clean-encrypted` | This PDF is protected by a password. Vestige does not clean it. | Ce PDF est protégé par un mot de passe. Vestige ne le nettoie pas. |
| `clean-limits-title` | What Vestige cannot remove | Ce que Vestige ne peut pas enlever |
| `clean-limit-visible` | What you can see: faces, places, text in the picture, watermarks. | Ce qu’on voit : visages, lieux, texte dans l’image, filigranes. |
| `clean-limit-colour` | Colour profiles are kept, so colours stay right. | Les profils de couleur sont gardés, pour que les couleurs restent justes. |
| `clean-limit-pdf` | PDF pages, notes, forms and attached files stay as they are. | Les pages, notes, formulaires et fichiers joints d’un PDF restent tels quels. |
| `clean-limit-office` | Tracked changes are not accepted or rejected for you. | Les modifications suivies ne sont ni acceptées ni refusées à votre place. |
| `clean-limit-copies` | Other copies (cloud, e-mail, backups) and the file name are not changed. | Les autres copies (nuage, courriel, sauvegardes) et le nom du fichier ne changent pas. |
| `clean-demo` | Demo: three sample files made by Vestige, with fake details. | Démo : trois fichiers d’exemple faits par Vestige, avec de faux détails. |

## 7. Privacy and safety rules

- No network: the clean crate has no network crate (guard test); the flow test checks no request
  and an empty ledger.
- Files are opened read-only; the only write is the new copy in the same folder, via a temporary
  name and a rename; the original's bytes are compared before and after a clean (test).
- Paths come from Tauri's drag-and-drop event in Rust; the window gets file names and findings
  only, never a path; commands take an id from the current list, not a path from the window.
- Every parser is bounded (sizes, counts, nesting depth, no offset loops) and fuzzed in tests
  with truncated and corrupted samples; a bad file gives "Could not read this file", never a
  crash or a partial copy.
- No logs with names, paths or values. No thumbnails or previews of the file are shown (nothing
  decoded), only the facts.

## 8. Tests planned (sample files we make ourselves)

All samples are **generated by test code** (byte by byte from the specs), with a made-up camera,
the GPS position of a made-up spot, names like "Sample Author" and dates in 2001. No real photo
or document.

- **JPEG:** Exif with GPS IFD; Exif thumbnail whose own JPEG carries a second Exif with different
  GPS; XMP with GPS and history; IPTC by-line; `COM`; maker note; Adobe `APP14` (must be kept);
  progressive and baseline; a file with `APP1` after `SOS` padding; truncated and garbage files.
  After cleaning: no Exif/XMP/IPTC/`COM`, `APP14` and ICC kept, scan data byte-identical (SHA-256).
- **PNG:** `tEXt`, `zTXt` (compressed author), `iTXt` XMP, `eXIf` with GPS, `tIME`, wrong CRC
  (refused), chunks after `IEND`. After: image chunks byte-identical, CRCs valid.
- **WebP:** `VP8X` with `EXIF` and `XMP ` chunks; after: flags cleared, RIFF size right, image
  chunk identical.
- **PDF** (after approval): `/Info` with author; XMP in the catalog **and** on a page and an
  image; an incremental update that changed the author (older version must be gone: the old
  author string not anywhere in the copy's bytes); object and xref streams; encrypted file
  (refused); embedded file and annotation (listed, kept, said so).
- **Office:** docx with author, last-saved-by, company, template, custom property, thumbnail,
  two comments by two authors, `people.xml`, tracked insertion and deletion, `rsid`s, and an
  image with Exif GPS inside; after: none of those strings in any part, comments' markers gone,
  the document still a valid ZIP that a reader opens (structure test), tracked changes kept and
  reported, inner image cleaned. Same for a minimal xlsx and pptx.
- **ODF** (if approved): odt with `meta.xml`, thumbnail, annotation.
- **HEIC / MP4** (phase 3): minimal box-structured samples with Exif and `©xyz`; after: bytes
  blanked, offsets unchanged, box tree identical except the renamed `free` boxes.
- **Flow tests:** drop 3 files and a folder, clean, copies next to originals, originals
  unchanged (hash), `-clean-2` when a copy exists, unwritable folder, nothing sent, ledger empty,
  nothing stored, demo samples only in demo mode.
- **Guards:** no network crate in the clean crate; no path in any window payload; no `tracing`
  line with a name or path; never writes outside the original's folder.
- **Readability** for the Simple texts; language rules; native checklist item A31 (Windows and
  the Ubuntu VM: drag and drop from Explorer and from the Linux file manager).

## 9. Build order (after approval)

1. Phase 1, no new dependency: page, drag and drop, JPEG, PNG, WebP, Exif/XMP readers, clean,
   re-read, before/after, limits, demo samples, tests. Stop for review.
2. Phase 2: Office and ODF (own ZIP + `flate2` + `quick-xml`), PDF (`lopdf`), each after a
   `cargo deny` / `cargo audit` report. Stop for review.
3. Phase 3: HEIC (if the cleaned copy opens everywhere), MP4/MOV, Mark of the Web.

## 10. Questions for the owner

1. Approve **`lopdf`** for PDF (or keep PDF "show only")?
2. Approve **`quick-xml`** and **`flate2`** (already shipped) as direct dependencies for Office
   and ODF (with our own ZIP code)?
3. Add **ODF**, **MP4/MOV** and the Windows **"where it came from"** note, as proposed?
4. "Choose files" button: drag and drop only (recommended), or add `tauri-plugin-dialog`?
5. Copy name: `photo-clean.jpg` in both languages (recommended, stable), or translated
   (`photo-nettoyé.jpg` in French)?
