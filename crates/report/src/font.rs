//! The bundled Inter font: decoded once from the app's WOFF2 file, read with `skrifa` (character
//! to glyph mapping and glyph widths at a given weight).

use std::ops::Range;
use std::sync::{Arc, OnceLock};

use skrifa::instance::Size;
use skrifa::{FontRef, MetadataProvider};

use crate::ReportError;

/// The same file the window uses (`app/ui/fonts`, SIL Open Font License 1.1).
const INTER_WOFF2: &[u8] = include_bytes!("../../../app/ui/fonts/InterVariable.woff2");

pub(crate) const WEIGHT_REGULAR: f32 = 400.0;
pub(crate) const WEIGHT_BOLD: f32 = 650.0;

/// One character placed as a glyph.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlacedGlyph {
    pub(crate) id: u32,
    /// Width in ems (multiply by the font size).
    pub(crate) advance: f32,
    /// Bytes of the text this glyph stands for.
    pub(crate) range: Range<usize>,
}

/// Inter as TrueType bytes (variable font: one file for every weight).
#[derive(Debug, Clone)]
pub struct InterFont {
    ttf: Arc<Vec<u8>>,
}

impl InterFont {
    /// Decodes the bundled font (once per process).
    pub fn load() -> Result<Self, ReportError> {
        static TTF: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
        TTF.get_or_init(|| {
            let mut input = INTER_WOFF2;
            let ttf = woff2_patched::decode::convert_woff2_to_ttf(&mut input).ok()?;
            // Refuse a decode that does not parse as a font.
            FontRef::new(&ttf).ok()?;
            Some(Arc::new(ttf))
        })
        .clone()
        .map(|ttf| Self { ttf })
        .ok_or(ReportError::Font)
    }

    pub(crate) fn bytes(&self) -> Arc<Vec<u8>> {
        self.ttf.clone()
    }

    /// The glyphs of `text` at the given weight, one per character, left to right. No kerning
    /// or ligatures (plain Latin text does not need shaping). Control characters are skipped; a
    /// character the font lacks becomes the "missing glyph" box.
    pub(crate) fn glyphs(&self, text: &str, weight: f32) -> Vec<PlacedGlyph> {
        let Ok(font) = FontRef::new(&self.ttf) else {
            return Vec::new();
        };
        let location = font.axes().location([("wght", weight)]);
        let metrics = font.glyph_metrics(Size::unscaled(), &location);
        let units = f32::from(
            font.metrics(Size::unscaled(), &location)
                .units_per_em
                .max(1),
        );
        let charmap = font.charmap();
        text.char_indices()
            .filter(|(_, c)| !c.is_control())
            .map(|(start, c)| {
                let id = charmap.map(c).unwrap_or_default();
                PlacedGlyph {
                    id: id.to_u32(),
                    advance: metrics.advance_width(id).unwrap_or(units / 2.0) / units,
                    range: start..start + c.len_utf8(),
                }
            })
            .collect()
    }

    /// Width of `text` at `size` points and the given weight.
    pub(crate) fn width(&self, text: &str, size: f32, weight: f32) -> f32 {
        self.glyphs(text, weight)
            .iter()
            .map(|g| g.advance)
            .sum::<f32>()
            * size
    }

    /// Whether the font has a glyph for `c`.
    #[must_use]
    pub fn has_glyph(&self, c: char) -> bool {
        FontRef::new(&self.ttf)
            .ok()
            .and_then(|font| font.charmap().map(c))
            .is_some_and(|id| id.to_u32() != 0)
    }
}

/// Characters of `text` the font cannot draw (they would show as empty boxes). Line breaks and
/// other control characters are ignored.
#[must_use]
pub fn missing_glyphs(font: &InterFont, text: &str) -> Vec<char> {
    let mut missing: Vec<char> = text
        .chars()
        .filter(|c| !c.is_control() && !font.has_glyph(*c))
        .collect();
    missing.sort_unstable();
    missing.dedup();
    missing
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn bold_is_wider_than_regular_and_ranges_cover_the_text() {
        let font = InterFont::load().unwrap();
        let text = "Résumé";
        assert!(font.width(text, 10.0, WEIGHT_BOLD) > font.width(text, 10.0, WEIGHT_REGULAR));
        let glyphs = font.glyphs(text, WEIGHT_REGULAR);
        assert_eq!(glyphs.len(), 6, "one glyph per character");
        assert_eq!(glyphs[1].range, 1..3, "é is two bytes");
        assert_eq!(glyphs.last().unwrap().range.end, text.len());
        assert!(glyphs.iter().all(|g| g.id != 0 && g.advance > 0.0));
    }
}
