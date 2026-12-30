use std::sync::Arc;

use anyhow::{Context, Result};
use krilla::text::{Font, GlyphId, KrillaGlyph, Tag};
use rustybuzz::{Face, UnicodeBuffer, Variation, ttf_parser};

use crate::{Fit, FitMode, TextStyle};

const REGULAR: &[u8] = include_bytes!("../../../resources/fonts/PlusJakartaSans.ttf");
const ITALIC: &[u8] = include_bytes!("../../../resources/fonts/PlusJakartaSans-Italic.ttf");

#[derive(Clone)]
pub(crate) struct Typeface {
    pub font: Font,
    bytes: Arc<Vec<u8>>,
    weight: u16,
}

impl Typeface {
    pub fn new(bytes: Option<&[u8]>, weight: u16, italic: bool) -> Result<Self> {
        let bytes = Arc::new(
            bytes
                .unwrap_or(if italic { ITALIC } else { REGULAR })
                .to_vec(),
        );
        let font = Font::new_variable(
            bytes.clone().into(),
            0,
            &[(Tag::new(b"wght"), f32::from(weight))],
        )
        .context("font tidak valid atau tidak didukung")?;
        Ok(Self {
            font,
            bytes,
            weight,
        })
    }

    fn face(&self) -> Result<Face<'_>> {
        let mut face = Face::from_slice(&self.bytes, 0).context("font tidak dapat dibentuk")?;
        face.set_variations(&[Variation {
            tag: ttf_parser::Tag::from_bytes(b"wght"),
            value: f32::from(self.weight),
        }]);
        Ok(face)
    }
}

#[derive(Clone)]
pub(crate) struct TextLine {
    pub text: String,
    pub glyphs: Vec<KrillaGlyph>,
    pub width: f32,
    pub missing_glyph: bool,
}

#[derive(Clone)]
pub(crate) struct TextLayout {
    pub lines: Vec<TextLine>,
    pub size: f32,
    pub ascent: f32,
    pub line_height: f32,
    pub height: f32,
    pub overflow: bool,
}

fn shape(face: &Face<'_>, text: &str, size: f32, spacing: f32) -> TextLine {
    let mut buffer = UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let shaped = rustybuzz::shape(face, &[], buffer);
    let infos = shaped.glyph_infos();
    let mut boundaries: Vec<_> = infos.iter().map(|glyph| glyph.cluster as usize).collect();
    boundaries.push(text.len());
    boundaries.sort_unstable();
    boundaries.dedup();
    let units = face.units_per_em() as f32;
    let mut width = 0.0;
    let mut missing_glyph = false;
    let glyphs = infos
        .iter()
        .zip(shaped.glyph_positions())
        .enumerate()
        .map(|(index, (info, position))| {
            let start = info.cluster as usize;
            let end = boundaries
                .get(boundaries.partition_point(|value| *value <= start))
                .copied()
                .unwrap_or(text.len());
            let next_cluster = infos
                .get(index + 1)
                .is_some_and(|next| next.cluster != info.cluster);
            let advance =
                position.x_advance as f32 / units + if next_cluster { spacing / size } else { 0.0 };
            width += advance * size;
            missing_glyph |= info.glyph_id == 0;
            KrillaGlyph {
                glyph_id: GlyphId::new(info.glyph_id),
                text_range: start..end,
                x_advance: advance,
                x_offset: position.x_offset as f32 / units,
                y_offset: position.y_offset as f32 / units,
                y_advance: position.y_advance as f32 / units,
                location: None,
            }
        })
        .collect();
    TextLine {
        text: text.into(),
        glyphs,
        width,
        missing_glyph,
    }
}

fn wrap(
    face: &Face<'_>,
    text: &str,
    size: f32,
    spacing: f32,
    width: f32,
    limit: usize,
) -> Vec<TextLine> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
                continue;
            }
            let candidate = format!("{current} {word}");
            if shape(face, &candidate, size, spacing).width <= width {
                current = candidate;
            } else {
                lines.push(shape(face, &current, size, spacing));
                if lines.len() > limit {
                    return lines;
                }
                current = word.into();
            }
        }
        lines.push(shape(face, &current, size, spacing));
        if lines.len() > limit {
            return lines;
        }
    }
    lines
}

pub(crate) fn layout(
    typeface: &Typeface,
    text: &str,
    style: &TextStyle,
    fit: &Fit,
    width: f32,
    height: f32,
) -> Result<TextLayout> {
    let face = typeface.face()?;
    let spacing = style.letter_spacing.to_pt() as f32;
    let limit = if fit.mode == FitMode::Shrink {
        1
    } else {
        fit.max_lines as usize
    };
    let text = text.replace(['\r', '\t'], " ");
    let make = |size: f32| {
        let lines = if fit.mode == FitMode::WrapShrink {
            wrap(&face, &text, size, spacing, width, limit)
        } else if fit.mode == FitMode::Shrink {
            vec![shape(&face, &text.replace('\n', " "), size, spacing)]
        } else {
            text.lines()
                .take(limit + 1)
                .map(|line| shape(&face, line, size, spacing))
                .collect()
        };
        let units = face.units_per_em() as f32;
        let ascent = size * f32::from(face.ascender()) / units;
        let glyph_height = ascent - size * f32::from(face.descender()) / units;
        let line_height = size * f32::from(style.line_height_pct) / 100.0;
        let total = if lines.is_empty() {
            0.0
        } else {
            glyph_height + line_height * (lines.len() - 1) as f32
        };
        let overflow =
            lines.len() > limit || total > height || lines.iter().any(|line| line.width > width);
        TextLayout {
            lines,
            size,
            ascent,
            line_height,
            height: total,
            overflow,
        }
    };
    let mut layout = make(style.font_size.to_pt() as f32);
    if layout.overflow && fit.mode != FitMode::None {
        let min = fit.min_font_size.0;
        layout = make(fit.min_font_size.to_pt() as f32);
        let mut low = (min + 24) / 25;
        let mut high = style.font_size.0 / 25;
        while low <= high {
            let middle = (low + high) / 2;
            let candidate = make(middle as f32 * 0.25);
            if candidate.overflow {
                high = middle - 1;
            } else {
                layout = candidate;
                low = middle + 1;
            }
        }
    }
    if layout.overflow {
        let line_count = layout.lines.len();
        let first_height = layout.height - layout.line_height * line_count.saturating_sub(1) as f32;
        let fitting = if height < first_height {
            0
        } else {
            (1 + ((height - first_height) / layout.line_height).floor() as usize).min(limit)
        };
        layout.lines.truncate(fitting);
        let truncated = layout.lines.len() < line_count;
        let last = layout.lines.len().saturating_sub(1);
        for (index, line) in layout.lines.iter_mut().enumerate() {
            if line.width > width || (truncated && index == last) {
                let elided = &line.text;
                let mut result = shape(&face, "…", layout.size, spacing);
                if result.width > width {
                    *line = shape(&face, "", layout.size, spacing);
                    continue;
                }
                let boundaries: Vec<_> = elided.char_indices().map(|(offset, _)| offset).collect();
                let mut low = 0;
                let mut high = boundaries.len();
                while low < high {
                    let middle = (low + high) / 2;
                    let end = boundaries[middle];
                    let candidate =
                        shape(&face, &format!("{}…", &elided[..end]), layout.size, spacing);
                    if candidate.width <= width {
                        result = candidate;
                        low = middle + 1;
                    } else {
                        high = middle;
                    }
                }
                *line = result;
            }
        }
        layout.height = if layout.lines.is_empty() {
            0.0
        } else {
            first_height + layout.line_height * (layout.lines.len() - 1) as f32
        };
    }
    Ok(layout)
}
