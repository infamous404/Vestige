//! Reads files with Clean a file's own reader and prints what each one reveals, for the privacy
//! audit before going public (`docs/release-checklist.md`):
//!
//! `cargo run -p vestige-clean --example inspect_files -- <file>...`
//!
//! Prints one block per file: its format and every finding (group, field, value, where). Files
//! Vestige cannot read are listed with the reason. Reads only; writes nothing.
#![allow(clippy::print_stdout)]

fn main() {
    let mut read = 0;
    for arg in std::env::args().skip(1) {
        let path = std::path::Path::new(&arg);
        match vestige_clean::inspect(path) {
            Ok(report) => {
                read += 1;
                println!(
                    "{arg}: {:?}, {} finding(s)",
                    report.format,
                    report.findings.len()
                );
                for f in &report.findings {
                    println!(
                        "    {:?} | {} = {} | {}",
                        f.group, f.field, f.value, f.location
                    );
                }
            }
            Err(problem) => println!("{arg}: not read ({problem})"),
        }
    }
    println!("{read} file(s) read");
}
