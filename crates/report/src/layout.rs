//! Lays text blocks out on A4 pages: word wrapping from the font's own glyph widths, page
//! breaks, a page number at the bottom. Text and a few rectangles only.

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph, Tag};

use crate::font::{InterFont, WEIGHT_BOLD, WEIGHT_REGULAR};
use crate::{Block, ReportError};

/// A4 in points.
const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN: f32 = 56.0;
const BOTTOM: f32 = PAGE_H - 64.0;
const TEXT_W: f32 = PAGE_W - 2.0 * MARGIN;

type Rgb = (u8, u8, u8);
const INK: Rgb = (17, 17, 18);
const GREY: Rgb = (90, 91, 96);
const ACCENT: Rgb = (49, 70, 208);
const DANGER: Rgb = (158, 42, 28);
const DANGER_BG: Rgb = (251, 228, 225);

/// How one kind of block is set.
struct Style {
    size: f32,
    bold: bool,
    color: Rgb,
    /// Space above the block and between its lines.
    before: f32,
    leading: f32,
    indent: f32,
}

fn style(block: &Block) -> Style {
    let s = |size, bold, color, before, indent| Style {
        size,
        bold,
        color,
        before,
        leading: size * 1.45,
        indent,
    };
    match block {
        Block::Title(_) => s(24.0, true, INK, 0.0, 0.0),
        Block::Meta(_) => s(9.5, false, GREY, 6.0, 0.0),
        Block::Warning(_) => s(10.0, false, DANGER, 16.0, 14.0),
        Block::Heading(_) => s(15.0, true, INK, 24.0, 0.0),
        Block::Subheading(_) => s(11.0, true, INK, 12.0, 0.0),
        Block::Paragraph(_) => s(10.5, false, INK, 6.0, 0.0),
        Block::Bullet(_) => s(10.5, false, INK, 4.0, 14.0),
        Block::Score { .. } => s(40.0, true, INK, 8.0, 0.0),
    }
}

/// Breaks `text` into lines no wider than `max` points. A word longer than a line (an address)
/// is cut between characters. Non-breaking spaces never break.
fn wrap(font: &InterFont, text: &str, size: f32, weight: f32, max: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split(' ').filter(|w| !w.is_empty()) {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if font.width(&candidate, size, weight) <= max {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            // The word alone: keep it, or cut it if it is wider than a whole line.
            for c in word.chars() {
                let mut longer = line.clone();
                longer.push(c);
                if !line.is_empty() && font.width(&longer, size, weight) > max {
                    lines.push(std::mem::take(&mut line));
                    line.push(c);
                } else {
                    line = longer;
                }
            }
        }
        lines.push(line);
    }
    lines
}

fn fill(color: Rgb) -> Fill {
    Fill {
        paint: rgb::Color::new(color.0, color.1, color.2).into(),
        opacity: NormalizedF32::ONE,
        ..Fill::default()
    }
}

fn rect(surface: &mut Surface<'_>, x: f32, y: f32, w: f32, h: f32, color: Rgb) {
    let Some(r) = Rect::from_xywh(x, y, w, h) else {
        return;
    };
    let mut path = PathBuilder::new();
    path.push_rect(r);
    if let Some(path) = path.finish() {
        surface.set_fill(Some(fill(color)));
        surface.draw_path(&path);
    }
}

struct Fonts {
    metrics: InterFont,
    regular: Font,
    bold: Font,
}

impl Fonts {
    fn load() -> Result<Self, ReportError> {
        let metrics = InterFont::load()?;
        let wght = Tag::new(b"wght");
        let make = |weight: f32| {
            Font::new_variable(metrics.bytes().into(), 0, &[(wght, weight)])
                .ok_or(ReportError::Font)
        };
        Ok(Self {
            regular: make(WEIGHT_REGULAR)?,
            bold: make(WEIGHT_BOLD)?,
            metrics,
        })
    }

    fn pick(&self, bold: bool) -> (Font, f32) {
        if bold {
            (self.bold.clone(), WEIGHT_BOLD)
        } else {
            (self.regular.clone(), WEIGHT_REGULAR)
        }
    }
}

/// One line ready to draw.
struct Line {
    text: String,
    x: f32,
    /// Baseline.
    y: f32,
    size: f32,
    bold: bool,
    color: Rgb,
}

/// A filled rectangle behind or beside text.
struct Box {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Rgb,
}

#[derive(Default)]
struct PagePlan {
    boxes: Vec<Box>,
    lines: Vec<Line>,
}

/// Places every block on pages (pure layout, no PDF yet).
fn paginate(blocks: &[Block], fonts: &Fonts) -> Vec<PagePlan> {
    let mut pages = vec![PagePlan::default()];
    let mut y = MARGIN;
    for block in blocks {
        let st = style(block);
        let (_, weight) = fonts.pick(st.bold);
        let text = match block {
            Block::Score { score, .. } => score.to_string(),
            other => other.text(),
        };
        let width = TEXT_W
            - st.indent
            - if matches!(block, Block::Warning(_)) {
                14.0
            } else {
                0.0
            };
        let lines = wrap(&fonts.metrics, &text, st.size, weight, width);
        let height = st.leading * lines.len() as f32;
        // Keep headings with what follows, and short blocks whole.
        let keep = match block {
            Block::Heading(_) | Block::Subheading(_) => height + 48.0,
            Block::Warning(_) | Block::Score { .. } => height + 16.0,
            _ => st.leading,
        };
        if y + st.before + keep > BOTTOM && y > MARGIN {
            pages.push(PagePlan::default());
            y = MARGIN;
        } else if y > MARGIN {
            y += st.before;
        }

        let page_at_start = pages.len();
        let top = y;
        for (i, line) in lines.iter().enumerate() {
            if y + st.leading > BOTTOM {
                pages.push(PagePlan::default());
                y = MARGIN;
            }
            let baseline = y + st.size;
            let page = pages.last_mut().unwrap_or_else(|| unreachable!());
            if i == 0 && matches!(block, Block::Bullet(_)) {
                page.lines.push(Line {
                    text: "•".into(),
                    x: MARGIN + 2.0,
                    y: baseline,
                    size: st.size,
                    bold: false,
                    color: GREY,
                });
            }
            page.lines.push(Line {
                text: line.clone(),
                x: MARGIN + st.indent,
                y: baseline,
                size: st.size,
                bold: st.bold,
                color: st.color,
            });
            y += st.leading;
        }

        match block {
            // A tinted box with a bar on the left, behind the warning (kept on one page above).
            Block::Warning(_) if pages.len() == page_at_start => {
                let page = pages.last_mut().unwrap_or_else(|| unreachable!());
                page.boxes.push(Box {
                    x: MARGIN,
                    y: top - 8.0,
                    w: TEXT_W,
                    h: height + 16.0,
                    color: DANGER_BG,
                });
                page.boxes.push(Box {
                    x: MARGIN,
                    y: top - 8.0,
                    w: 3.0,
                    h: height + 16.0,
                    color: DANGER,
                });
                y += 8.0;
            }
            Block::Score { level, .. } => {
                let page = pages.last_mut().unwrap_or_else(|| unreachable!());
                let score_w = fonts.metrics.width(&text, st.size, weight);
                page.lines.push(Line {
                    text: format!("/ 100   {level}"),
                    x: MARGIN + score_w + 10.0,
                    y: top + st.size,
                    size: 13.0,
                    bold: false,
                    color: GREY,
                });
            }
            Block::Heading(_) => {
                let page = pages.last_mut().unwrap_or_else(|| unreachable!());
                page.boxes.push(Box {
                    x: MARGIN,
                    y: y + 2.0,
                    w: 28.0,
                    h: 2.0,
                    color: ACCENT,
                });
                y += 6.0;
            }
            _ => {}
        }
    }
    pages
}

pub(crate) fn page_count(blocks: &[Block]) -> Result<usize, ReportError> {
    Ok(paginate(blocks, &Fonts::load()?).len())
}

pub(crate) fn render(
    blocks: &[Block],
    title: &str,
    language: &str,
) -> Result<Vec<u8>, ReportError> {
    let fonts = Fonts::load()?;
    let pages = paginate(blocks, &fonts);
    let mut document = Document::new();
    let settings = || PageSettings::from_wh(PAGE_W, PAGE_H).ok_or(ReportError::Pdf);

    for (number, plan) in pages.iter().enumerate() {
        let mut page = document.start_page_with(settings()?);
        let mut surface = page.surface();
        for b in &plan.boxes {
            rect(&mut surface, b.x, b.y, b.w, b.h, b.color);
        }
        let mut draw = |line: &Line| {
            let (font, weight) = fonts.pick(line.bold);
            // One glyph per character, placed with the font's own widths.
            let glyphs: Vec<KrillaGlyph> = fonts
                .metrics
                .glyphs(&line.text, weight)
                .into_iter()
                .map(|g| KrillaGlyph {
                    glyph_id: GlyphId::new(g.id),
                    text_range: g.range,
                    x_advance: g.advance,
                    x_offset: 0.0,
                    y_offset: 0.0,
                    y_advance: 0.0,
                    location: None,
                })
                .collect();
            surface.set_fill(Some(fill(line.color)));
            surface.draw_glyphs(
                Point::from_xy(line.x, line.y),
                &glyphs,
                font,
                &line.text,
                line.size,
                false,
            );
        };
        for line in &plan.lines {
            draw(line);
        }
        draw(&Line {
            text: format!("Vestige · {}", number + 1),
            x: MARGIN,
            y: PAGE_H - 36.0,
            size: 8.5,
            bold: false,
            color: GREY,
        });
        surface.finish();
        page.finish();
    }

    document.set_metadata(
        Metadata::new()
            .title(title.to_owned())
            .language(language.to_owned())
            .creator("Vestige".to_owned()),
    );
    document.finish().map_err(|_| ReportError::Pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_respects_the_width_and_keeps_every_word() {
        let font = InterFont::load().unwrap();
        let text = "Vérifiez les paramètres de confidentialité de ce compte et limitez ce que \
                    le profil affiche publiquement, même à l’étranger.";
        let lines = wrap(&font, text, 10.5, WEIGHT_REGULAR, 200.0);
        assert!(lines.len() > 2);
        for line in &lines {
            assert!(font.width(line, 10.5, WEIGHT_REGULAR) <= 200.0, "{line}");
        }
        assert_eq!(lines.join(" "), text, "nothing lost, nothing added");
    }

    #[test]
    fn a_long_address_is_cut_instead_of_overflowing() {
        let font = InterFont::load().unwrap();
        let url = format!("https://example.com/{}", "a".repeat(200));
        let lines = wrap(&font, &url, 10.5, WEIGHT_REGULAR, 300.0);
        assert!(lines.len() > 1);
        assert!(
            lines
                .iter()
                .all(|l| font.width(l, 10.5, WEIGHT_REGULAR) <= 300.0)
        );
        assert_eq!(lines.concat(), url);
    }

    #[test]
    fn non_breaking_spaces_do_not_break() {
        let font = InterFont::load().unwrap();
        let lines = wrap(
            &font,
            "Mode démo\u{a0}: données fictives",
            10.5,
            WEIGHT_REGULAR,
            60.0,
        );
        assert!(lines.iter().any(|l| l.contains("démo\u{a0}:")), "{lines:?}");
    }
}
