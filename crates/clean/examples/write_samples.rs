//! Writes Vestige's generated sample files (made-up details only) into a folder, for native
//! testing of Clean a file (`docs/native-test-checklist.md`, A31):
//!
//! `cargo run -p vestige-clean --example write_samples -- <folder>`
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use vestige_clean::samples;

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("usage: write_samples <folder>");
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    for (name, bytes) in [
        ("sample-photo.jpg", samples::jpeg()),
        ("sample-image.png", samples::png()),
        ("sample-image.webp", samples::webp()),
        ("sample-report.pdf", samples::pdf()),
        ("sample-report.docx", samples::docx()),
        ("sample-sheet.xlsx", samples::xlsx()),
        ("sample-slides.pptx", samples::pptx()),
        ("sample-text.odt", samples::odt()),
        ("sample-video.mp4", samples::mp4()),
        ("sample-video.mov", samples::mov()),
        ("sample-photo.heic", samples::heic()),
    ] {
        std::fs::write(dir.join(name), bytes).unwrap();
        println!("{name}");
    }
}
