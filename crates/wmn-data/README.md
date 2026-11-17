# vestige-wmn-data: the WhatsMyName site list

This crate carries **one third-party dataset and nothing else**: the WhatsMyName list of websites
and how to tell whether a username has a public profile on each of them. Vestige uses it for the
optional username check.

## Attribution

- **Title:** WhatsMyName (`wmn-data.json`, with `wmn-data-schema.json`)
- **Authors:** Micah Hoffman and the WhatsMyName contributors (listed in the file's `authors`
  field)
- **Source:** <https://github.com/WebBreacher/WhatsMyName>, commit
  `abcb19d6809f0e963e353819c571133b45b6a106`
- **Date:** 2026-11-09, the project's final dataset (691 sites). The project is archived and no
  longer maintained, so detections will get less accurate over time.
- **License:** Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0),
  <https://creativecommons.org/licenses/by-sa/4.0/>. Copyright notice in `LICENSE.md`.
- **Changes:** none. The files in `data/` are byte-for-byte copies of the upstream files.

| File | SHA-256 |
|---|---|
| `data/wmn-data.json` | `a8b8385bee4b4c79f1fcdd458749ec89ba9d8dab94230353d09020b90b436324` |
| `data/wmn-data-schema.json` | `4873664a545918e7cbc4f1ba69bd915ead7ac5d36a428f413ede6510602e5266` |
| `LICENSE.md` | `3eab49aa5cabc24918c11aab97dfe8873e0641317b898d989c993c4283a4d84b` |

A test in `vestige-providers` fails if `wmn-data.json` changes.

## How the dataset stays separate from Vestige's code

Vestige's code is licensed MIT OR Apache-2.0. This dataset is CC BY-SA 4.0, a share-alike
license: anyone who **adapts** the dataset must share the adaptation under the same license.

- The dataset is kept **unmodified** in this crate, which is licensed `CC-BY-SA-4.0` (not MIT or
  Apache) so that `cargo deny`, the SBOM and anyone reading `Cargo.toml` see the difference.
- Vestige's own code (the parser, the filters, the HTTP checks, the category groups and the list
  of sensitive categories, in `vestige-providers` and `vestige-core`) reads the file at runtime.
  Choosing which entries to use is use of the data, not an adaptation of it; nothing is
  rewritten back into the dataset.
- The app shows the attribution next to username results and in Settings → Data sources.
- If Vestige ever ships a changed or extended site list, that list must be published under
  CC BY-SA 4.0 too, in this crate or a similar data-only one, never mixed into the MIT/Apache code.
