// SPDX-License-Identifier: GPL-2.0-only
//! Lay out a text in which the characters have different styles (#4426).
//!
//! Each piece of a line with one style has its own font. The pieces stand on one base line, and
//! a piece starts where the piece before it stops.
use super::{
    AlignX, BRepBuilder, Compound, Font, Options, Plan, Point3, TextDrawing, line_plan,
    sketch_font_as, text_font_aspect::native_face,
};
use crate::sketch::sketch_text_width_factor;
use oblikovati_api::types::{SketchTextRun, SketchTextStyle};

/// Characters of one line that have the same style.
struct Piece<'a> {
    text: &'a str,
    run: SketchTextRun,
}

struct Measured {
    font: Font,
    plan: Plan,
    width: f64,
    run: SketchTextRun,
}

fn line_start(align: AlignX, width: f64) -> f64 {
    match align {
        AlignX::Left => 0.0,
        AlignX::Center => -width * 0.5,
        AlignX::Right => -width,
    }
}

/// The pieces of one line, each with the place where it starts.
fn placed_pieces(
    style: &SketchTextStyle,
    size: f64,
    align: AlignX,
    line: &[Piece<'_>],
) -> Result<Vec<(f64, Measured)>, String> {
    let measured = line.iter().map(|piece| measure(style, size, piece));
    let measured = measured.collect::<Result<Vec<_>, _>>()?;
    let width: f64 = measured.iter().map(|piece| piece.width).sum();
    let mut next = line_start(align, width);
    let placed = measured.into_iter().map(|piece| {
        let start = next;
        next += piece.width;
        (start, piece)
    });
    Ok(placed.collect())
}

/// Draw the text with `advance` between the base lines.
pub(super) fn render(
    style: &SketchTextStyle,
    size: f64,
    align: AlignX,
    advance: f64,
) -> Result<TextDrawing, String> {
    let builder = BRepBuilder::default();
    let mut letters = Compound::default();
    builder.make_compound(&mut letters);
    let mut rules = Vec::new();
    for (row, line) in styled_lines(style).iter().enumerate() {
        let base = -(row as f64) * advance;
        for (start, piece) in placed_pieces(style, size, align, line)? {
            piece.draw(&builder, &mut letters, [start, base])?;
            piece.add_rules(&mut rules, [start, base]);
        }
    }
    let letters = letters.into_shape();
    Ok(TextDrawing { letters, rules })
}

/// A character without a run has the plain style.
fn styled_lines(style: &SketchTextStyle) -> Vec<Vec<Piece<'_>>> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    let mut lines = vec![Vec::<Piece<'_>>::new()];
    let mut from = 0;
    let content = style.content.as_str();
    for (position, (at, character)) in (0..).zip(content.char_indices()) {
        if character == '\n' {
            lines.push(Vec::new());
            continue;
        }
        let end = at + character.len_utf8();
        if let Some(line) = lines.last_mut() {
            append_styled_char(line, content, &mut from, at, end, run_at(runs, position));
        }
    }
    lines
}

fn append_styled_char<'a>(
    line: &mut Vec<Piece<'a>>,
    content: &'a str,
    from: &mut usize,
    at: usize,
    end: usize,
    run: SketchTextRun,
) {
    match line.last_mut() {
        Some(piece) if piece.run == run => piece.text = &content[*from..end],
        _ => {
            *from = at;
            line.push(Piece {
                text: &content[at..end],
                run,
            });
        }
    }
}

/// The style at a position, without the range and the color, which do not change the layout.
fn run_at(runs: &[SketchTextRun], position: u32) -> SketchTextRun {
    let run = runs
        .iter()
        .find(|run| (run.start..run.end).contains(&position));
    SketchTextRun {
        start: 0,
        end: 0,
        color: None,
        ..run.cloned().unwrap_or_default()
    }
}

fn measure(style: &SketchTextStyle, size: f64, piece: &Piece<'_>) -> Result<Measured, String> {
    let percent = piece.run.width_percent.as_deref().unwrap_or(&100.0);
    let width = sketch_text_width_factor(*percent);
    let width = width.ok_or_else(|| {
        format!("sketch text width {percent:?}: expected positive native font scale")
    })?;
    let aspect = native_face(piece.run.bold, piece.run.italic);
    let font = sketch_font_as(style, aspect, size, width)?;
    let next = piece.text.chars().skip(1).map(u32::from);
    let next = next.chain(std::iter::once(0));
    let advances = piece.text.chars().map(u32::from).zip(next);
    Ok(Measured {
        width: advances
            .map(|(this, next)| font.advance_x_of(this, next))
            .sum(),
        plan: line_plan(&font, piece.text)?,
        font,
        run: piece.run.clone(),
    })
}

impl Measured {
    fn draw(
        &self,
        builder: &BRepBuilder,
        letters: &mut Compound,
        [x, y]: [f64; 2],
    ) -> Result<(), String> {
        if self.plan.items().is_empty() {
            return Ok(());
        }
        let mut options = Options::default();
        options.pen.set_location(Point3::new(x, y, 0.0));
        let shape = self.font.render_plan_with(&self.plan, &options);
        if shape.is_null() {
            return Err(format!(
                "sketch text at [{x}, {y}]: expected native glyph outlines"
            ));
        }
        let added = builder.add(letters, &shape);
        added.map_err(|cause| cause.to_string())
    }

    /// The font tells where its lines are.
    fn add_rules(&self, rules: &mut Vec<[[f64; 2]; 2]>, [x, y]: [f64; 2]) {
        let heights = [
            (self.run.underline, self.font.underline_position()),
            (self.run.strike_through, self.font.strikeout_position()),
        ];
        for (_, height) in heights.into_iter().filter(|(drawn, _)| *drawn) {
            rules.push([[x, y + height], [x + self.width, y + height]]);
        }
    }
}
