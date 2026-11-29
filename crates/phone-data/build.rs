//! Lists the bundled libphonenumber files so `lib.rs` can embed them with `include_str!`.
//! Reads only `data/` and writes only `OUT_DIR/files.rs`; no network, no other program.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=data");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut out = String::new();
    for (name, dir) in [
        ("GEOCODING_EN", "geocoding/en"),
        ("GEOCODING_FR", "geocoding/fr"),
        ("CARRIER_EN", "carrier/en"),
    ] {
        let mut codes: Vec<u16> = fs::read_dir(root.join(dir))
            .unwrap_or_else(|e| panic!("cannot read data/{dir}: {e}"))
            .filter_map(|e| {
                let file = e.ok()?.file_name().into_string().ok()?;
                file.strip_suffix(".txt")?.parse().ok()
            })
            .collect();
        codes.sort_unstable();
        let _ = writeln!(
            out,
            "/// `data/{dir}/<country code>.txt`, by country calling code."
        );
        let _ = writeln!(out, "pub static {name}: &[(u16, &str)] = &[");
        for code in codes {
            let _ = writeln!(
                out,
                "    ({code}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/data/{dir}/{code}.txt\"))),"
            );
        }
        let _ = writeln!(out, "];");
    }
    let dest = Path::new(&env::var("OUT_DIR").unwrap_or_else(|_| panic!("OUT_DIR not set")))
        .join("files.rs");
    fs::write(dest, out).unwrap_or_else(|e| panic!("cannot write files.rs: {e}"));
}
