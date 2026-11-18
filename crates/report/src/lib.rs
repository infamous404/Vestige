//! PDF export of a result. Pure Rust, in memory, no network: the caller decides where the bytes
//! go. Text is set in Inter, the font bundled with the app (read from the same WOFF2 file the
//! window uses), so French accents and typographic marks render the same everywhere.
//!
//! Two steps: [`content::build`] turns a result into a list of text blocks (titles, paragraphs,
//! bullets) in the chosen language, and [`render`] lays those blocks out on A4 pages.

pub mod content;
mod font;
pub mod json;
mod layout;

pub use content::{Block, ReportOptions, build};
pub use font::{InterFont, missing_glyphs};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ReportError {
    #[error("the bundled font could not be read")]
    Font,
    #[error("the PDF could not be written")]
    Pdf,
}

/// Renders blocks to a PDF file (bytes). `title` and `language` go in the file's properties.
pub fn render(blocks: &[Block], title: &str, language: &str) -> Result<Vec<u8>, ReportError> {
    layout::render(blocks, title, language)
}

/// How many pages `blocks` take (same layout as [`render`]).
pub fn page_count(blocks: &[Block]) -> Result<usize, ReportError> {
    layout::page_count(blocks)
}
