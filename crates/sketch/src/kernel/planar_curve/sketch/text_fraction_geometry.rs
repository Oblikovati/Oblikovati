// SPDX-License-Identifier: GPL-2.0-only
//! Lay out stacked fraction boxes with Martensite's measured analytic glyphs.
use super::{AlignX, line_plan, sketch_font};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Compound, Shape},
};
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon};
use martensite_tkv3d::{
    brep_font::BRepFontBuilderTextPlan as Plan,
    std_prs::{StdPrsBRepFont as Font, StdPrsBRepFontTextOptions as Options},
};
use oblikovati_api::types::{SketchTextFraction, SketchTextStyle};

// Text composition ratios. These define the visible form and do not set a kernel tolerance.
const FRACTION_SCALE: f64 = 0.62;
const FRACTION_PADDING: f64 = 0.10;
const FRACTION_BAR_THICKNESS: f64 = 0.055;
const FRACTION_AXIS_HEIGHT: f64 = 0.42;

pub(super) fn render(
    font: &Font,
    options: &Options,
    style: &SketchTextStyle,
    ranges: &[SketchTextFraction],
    advance: f64,
    width: f32,
) -> Result<Shape, String> {
    let small = sketch_font(style, font.size() * FRACTION_SCALE, width)?;
    let input = fraction_lines(&style.content, ranges)?;
    let (builder, mut geometry) = new_compound();
    let drawing = FractionDrawing::new(font, &small, &builder, width);
    drawing.place_all(&mut geometry, &input, options.horizontal_alignment, advance)?;
    Ok(geometry.into_shape())
}

fn new_compound() -> (BRepBuilder, Compound) {
    let builder = BRepBuilder::default();
    let mut geometry = Compound::default();
    builder.make_compound(&mut geometry);
    (builder, geometry)
}

enum Run<'a> {
    Text(&'a str),
    Fraction(&'a str, &'a str),
}

fn fraction_lines<'a>(
    content: &'a str,
    ranges: &[SketchTextFraction],
) -> Result<Vec<Vec<Run<'a>>>, String> {
    let offsets: Vec<_> = content
        .char_indices()
        .map(|(o, _)| o)
        .chain([content.len()])
        .collect();
    let (mut lines, mut current, mut from) = (Vec::new(), Vec::new(), 0);
    for range in ranges {
        from = push_fraction_range(content, &offsets, range, from, (&mut lines, &mut current))?;
    }
    push_literal(&mut lines, &mut current, &content[from..]);
    lines.push(current);
    Ok(lines)
}

fn push_fraction_range<'a>(
    content: &'a str,
    offsets: &[usize],
    range: &SketchTextFraction,
    from: usize,
    (lines, current): (&mut Vec<Vec<Run<'a>>>, &mut Vec<Run<'a>>),
) -> Result<usize, String> {
    let (first, last) = (offsets[range.start as usize], offsets[range.end as usize]);
    push_literal(lines, current, &content[from..first]);
    let (top, bottom) = content[first..last]
        .split_once('/')
        .ok_or_else(|| format!("fraction {range:?}: expected a slash separator"))?;
    current.push(Run::Fraction(top, bottom));
    Ok(last)
}

fn push_literal<'a>(lines: &mut Vec<Vec<Run<'a>>>, current: &mut Vec<Run<'a>>, literal: &'a str) {
    for (index, part) in literal.split('\n').enumerate() {
        if index != 0 {
            lines.push(std::mem::take(current));
        }
        if !part.is_empty() {
            current.push(Run::Text(part));
        }
    }
}

enum Measured {
    Literal(Plan),
    Fraction { top: Plan, bottom: Plan, width: f64 },
}
impl Measured {
    fn width(&self) -> f64 {
        match self {
            Self::Literal(plan) => plan.width(),
            Self::Fraction { width, .. } => *width,
        }
    }
}

struct FractionDrawing<'a> {
    font: &'a Font,
    small: &'a Font,
    builder: &'a BRepBuilder,
    horizontal_padding: f64,
}

impl<'a> FractionDrawing<'a> {
    fn new(font: &'a Font, small: &'a Font, builder: &'a BRepBuilder, width: f32) -> Self {
        Self {
            font,
            small,
            builder,
            horizontal_padding: font.size() * FRACTION_PADDING * f64::from(width),
        }
    }

    fn place_all(
        &self,
        geometry: &mut Compound,
        input: &[Vec<Run<'_>>],
        align: AlignX,
        advance: f64,
    ) -> Result<(), String> {
        for (index, row) in input.iter().enumerate() {
            let measured = self.measure(row)?;
            self.place_row(geometry, &measured, align, -(index as f64) * advance)?;
        }
        Ok(())
    }

    fn measure(&self, row: &[Run<'_>]) -> Result<Vec<Measured>, String> {
        row.iter()
            .map(|run| match run {
                Run::Text(text) => line_plan(self.font, text).map(Measured::Literal),
                Run::Fraction(top, bottom) => {
                    let (top, bottom) =
                        (line_plan(self.small, top)?, line_plan(self.small, bottom)?);
                    let width = top.width().max(bottom.width()) + 2. * self.horizontal_padding;
                    Ok(Measured::Fraction { top, bottom, width })
                }
            })
            .collect()
    }

    fn place_row(
        &self,
        geometry: &mut Compound,
        row: &[Measured],
        align: AlignX,
        baseline: f64,
    ) -> Result<(), String> {
        let width: f64 = row.iter().map(Measured::width).sum();
        let mut x = aligned_start_x(align, width);
        for item in row {
            match item {
                Measured::Literal(run) => self.add(geometry, self.font, run, [x, baseline])?,
                Measured::Fraction { top, bottom, width } => {
                    self.place_fraction(geometry, (top, bottom), *width, [x, baseline])?;
                }
            }
            x += item.width();
        }
        Ok(())
    }

    fn place_fraction(
        &self,
        geometry: &mut Compound,
        (top, bottom): (&Plan, &Plan),
        width: f64,
        [x, y]: [f64; 2],
    ) -> Result<(), String> {
        let size = self.font.size();
        let bar = y + self.font.ascender() * FRACTION_AXIS_HEIGHT;
        let (top_pos, bot_pos) = self.fraction_positions(top, bottom, width, [x, bar], size);
        self.add(geometry, self.small, top, top_pos)?;
        self.add(geometry, self.small, bottom, bot_pos)?;
        let rule = fraction_bar(x, bar, width, size * FRACTION_BAR_THICKNESS)?;
        self.builder.add(geometry, &rule).map_err(|e| e.to_string())
    }

    fn fraction_positions(
        &self,
        top: &Plan,
        bottom: &Plan,
        width: f64,
        [x, bar]: [f64; 2],
        size: f64,
    ) -> ([f64; 2], [f64; 2]) {
        let gap = size * FRACTION_PADDING;
        let top_pos = [
            x + (width - top.width()) * 0.5,
            bar + gap + self.small.descender().abs(),
        ];
        let bot_pos = [
            x + (width - bottom.width()) * 0.5,
            bar - gap - self.small.ascender(),
        ];
        (top_pos, bot_pos)
    }

    fn add(
        &self,
        geometry: &mut Compound,
        font: &Font,
        plan: &Plan,
        [x, y]: [f64; 2],
    ) -> Result<(), String> {
        if plan.items().is_empty() {
            return Ok(());
        }
        let shape = render_plan_at(font, plan, [x, y])?;
        self.builder
            .add(geometry, &shape)
            .map_err(|e| e.to_string())
    }
}

fn aligned_start_x(align: AlignX, width: f64) -> f64 {
    match align {
        AlignX::Left => 0.,
        AlignX::Center => -width * 0.5,
        AlignX::Right => -width,
    }
}

fn render_plan_at(font: &Font, plan: &Plan, [x, y]: [f64; 2]) -> Result<Shape, String> {
    let mut options = Options::default();
    options.pen.set_location(Point3::new(x, y, 0.));
    let shape = font.render_plan_with(plan, &options);
    if shape.is_null() {
        return Err(format!(
            "fraction layout at [{x}, {y}]: expected native glyph outlines"
        ));
    }
    Ok(shape)
}

fn fraction_bar(x: f64, y: f64, width: f64, thickness: f64) -> Result<Shape, String> {
    let (y_bottom, y_top) = (y - thickness * 0.5, y + thickness * 0.5);
    let mut polygon = BRepBuilderAPIMakePolygon::new();
    for [px, py] in [
        [x, y_bottom],
        [x + width, y_bottom],
        [x + width, y_top],
        [x, y_top],
    ] {
        polygon
            .add_point(Point3::new(px, py, 0.))
            .map_err(|e| e.to_string())?;
    }
    polygon.close().map_err(|e| e.to_string())?;
    let wire = polygon.wire().map_err(|e| e.to_string())?;
    BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .and_then(|face| face.face())
        .map(Into::into)
        .map_err(|e| e.to_string())
}
