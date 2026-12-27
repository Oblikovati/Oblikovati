// SPDX-License-Identifier: GPL-2.0-only
//! Sketch text display samples analytic glyph edges; the model keeps only the text recipe.
use super::{SketchSamplingOptionsV1, sampling};
use crate::sketch::{sketch_text_width_factor, uniform_sketch_text_width};
use martensite_tkbrep::{
    brep::BRepBuilder, brep_adaptor::BRepAdaptorCurve, topexp::Explorer, topods, topods::Compound,
};
use martensite_tkernel::ncollection::String8;
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gcpnts::QuasiUniformDeflection;
use martensite_tkmath::{bnd::BoundingBox3, geom_abs::Shape, gp::Point3};
use martensite_tkservice::{
    font::{FontFontAspect, FontStrictLevel},
    graphic3d::{
        Graphic3dHorizontalTextAlignment as AlignX, Graphic3dVerticalTextAlignment as AlignY,
    },
};
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use martensite_tkv3d::{
    brep_font::BRepFontBuilderTextPlan as Plan,
    std_prs::{StdPrsBRepFont as Font, StdPrsBRepFontTextOptions as Options},
};
use oblikovati_api::types::{
    SketchTextFraction, SketchTextLineSpacing, SketchTextRun, SketchTextStyle,
    TEXT_LINE_SPACING_DOUBLE, TEXT_LINE_SPACING_EXACTLY, TEXT_LINE_SPACING_MULTIPLE,
    TEXT_LINE_SPACING_ONE_AND_HALF, TEXT_LINE_SPACING_SINGLE,
};

#[path = "text_baselines.rs"]
mod text_baselines;
#[path = "text_font_aspect.rs"]
mod text_font_aspect;
#[path = "text_fraction_geometry.rs"]
mod text_fraction_geometry;
#[path = "text_loops.rs"]
mod text_loops;
#[path = "text_styled_layout.rs"]
mod text_styled_layout;
pub(crate) use text_loops::{TextLoop, text_areas};

/// Derive independent glyph edge paths for preview or committed display.
/// Example: `sample_sketch_text(&style, anchor, options)?`.
pub fn sample_sketch_text(
    style: &SketchTextStyle,
    anchor: [f64; 2],
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    sampling::require_sampling_options(options)?;
    let size = working_em(style, anchor, options.working_scale)?;
    if style.content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let drawing = draw_text(style, size, options.working_scale)?;
    let shift = vertical_shift(&drawing.letters, &style.v_align.0)?;
    let placement = TextPlacement {
        anchor,
        shift,
        rotation: style.rotation,
    };
    place_drawing_paths(drawing, placement, options)
}

fn place_drawing_paths(
    drawing: TextDrawing,
    placement: TextPlacement,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut paths = sample_glyph_edges(&drawing.letters, placement, options)?;
    for rule in drawing.rules {
        paths.push(place_samples(rule.to_vec(), placement)?);
    }
    Ok(paths)
}

/// The letters, and the lines below or through the characters.
struct TextDrawing {
    letters: topods::Shape,
    rules: Vec<[[f64; 2]; 2]>,
}

fn working_em(style: &SketchTextStyle, anchor: [f64; 2], scale: f64) -> Result<f64, String> {
    let em = if style.font_size == 0. {
        style.height
    } else {
        style.font_size
    };
    let size = em / scale;
    let valid = scale > 0. && scale.is_finite() && size > 0. && size.is_finite();
    if valid && style.rotation.is_finite() && anchor.iter().all(|v| v.is_finite()) {
        return Ok(size);
    }
    Err(format!(
        "sketch text size {size:?}, scale {scale:?}, anchor {anchor:?}, rotation {:?}: expected positive finite size and scale and a finite placement",
        style.rotation
    ))
}

fn draw_text(style: &SketchTextStyle, size: f64, scale: f64) -> Result<TextDrawing, String> {
    if style
        .linked_fields
        .as_ref()
        .is_some_and(|fields| !fields.is_empty())
    {
        return Err(format!(
            "sketch text {:?}: expected linked fields to be resolved before shaping",
            style.content
        ));
    }
    let drawing = render_glyphs(style, size, scale)?;
    if drawing.letters.is_null() {
        return Err(format!(
            "sketch text in font {:?}: expected renderable glyph outlines",
            style.family
        ));
    }
    Ok(drawing)
}

fn sketch_font(style: &SketchTextStyle, size: f64, width: f32) -> Result<Font, String> {
    sketch_font_as(style, text_font_aspect::font_aspect(style)?, size, width)
}

fn sketch_font_as(
    style: &SketchTextStyle,
    aspect: FontFontAspect,
    size: f64,
    width: f32,
) -> Result<Font, String> {
    let font = resolve_sketch_font(&style.family, aspect, size)?;
    if !font.set_width_scaling(width) {
        return Err(format!(
            "sketch text width {width:?}: native font declined this scale"
        ));
    }
    Ok(font)
}

pub(super) fn resolve_sketch_font(
    family: &str,
    aspect: FontFontAspect,
    size: f64,
) -> Result<Font, String> {
    let (primary, search) = if family.is_empty() {
        ("sans-serif", FontStrictLevel::Any)
    } else {
        (family, FontStrictLevel::Aliases)
    };
    let font = Font::from_name(&native_string(primary)?, aspect, size, search);
    if font.is_valid() {
        return Ok(font);
    }
    resolve_fallback_font(family, aspect, size)?
        .ok_or_else(|| format!("sketch text font {primary:?}: expected an available font family"))
}

fn resolve_fallback_font(
    family: &str,
    aspect: FontFontAspect,
    size: f64,
) -> Result<Option<Font>, String> {
    for fallback in fallback_font_families(family) {
        let candidate = Font::from_name(
            &native_string(fallback)?,
            aspect,
            size,
            FontStrictLevel::Any,
        );
        if candidate.is_valid() {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

fn fallback_font_families(family: &str) -> &'static [&'static str] {
    if family.eq_ignore_ascii_case("Tahoma") || family.eq_ignore_ascii_case("Arial") {
        &["Liberation Sans", "Noto Sans", "DejaVu Sans", "sans-serif"]
    } else if family.eq_ignore_ascii_case("Times New Roman") {
        &["Liberation Serif", "Noto Serif", "DejaVu Serif", "serif"]
    } else {
        &[]
    }
}

fn glyph_width_factor(style: &SketchTextStyle) -> Result<f32, String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    let percent = uniform_sketch_text_width(&style.content, runs)
        .ok_or("sketch text width: expected one width for a text with stacked fractions")?;
    sketch_text_width_factor(percent).ok_or_else(|| {
        format!("sketch text width {percent:?}: expected positive native font scale")
    })
}

/// Runs go through the layout by pieces. A fraction has one style for all its characters.
fn render_glyphs(style: &SketchTextStyle, size: f64, scale: f64) -> Result<TextDrawing, String> {
    let spacing = validated_line_spacing(style)?;
    let align = horizontal_alignment(&style.h_align.0)?;
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    SketchTextRun::validate(Some(&style.content), runs).map_err(|e| e.to_string())?;
    if !runs.is_empty() && style.stacked_fractions.is_none() {
        let natural = sketch_font_as(style, FontFontAspect::Regular, size, 1.0)?.line_spacing();
        let advance = baseline_advance(spacing, natural, scale)?;
        return text_styled_layout::render(style, size, align, advance);
    }
    render_uniform_drawing(style, size, scale, spacing, align)
}

fn validated_line_spacing(
    style: &SketchTextStyle,
) -> Result<Option<&SketchTextLineSpacing>, String> {
    let spacing = style.line_spacing.as_deref();
    SketchTextLineSpacing::validate(spacing).map_err(|e| e.to_string())?;
    Ok(spacing.filter(|choice| choice.mode != TEXT_LINE_SPACING_SINGLE))
}

fn render_uniform_drawing(
    style: &SketchTextStyle,
    size: f64,
    scale: f64,
    spacing: Option<&SketchTextLineSpacing>,
    align: AlignX,
) -> Result<TextDrawing, String> {
    let width = glyph_width_factor(style)?;
    let font = sketch_font(style, size, width)?;
    let options = Options {
        horizontal_alignment: align,
        vertical_alignment: AlignY::Topfirstline,
        ..Default::default()
    };
    let advance = baseline_advance(spacing, font.line_spacing(), scale)?;
    let letters = render_uniform(&font, &options, style, advance, width)?;
    let rules = fraction_rules(style, &font, &letters)?;
    Ok(TextDrawing { rules, letters })
}

fn render_uniform(
    font: &Font,
    options: &Options,
    style: &SketchTextStyle,
    advance: f64,
    width: f32,
) -> Result<topods::Shape, String> {
    let fractions = style.stacked_fractions.as_deref().unwrap_or_default();
    if !fractions.is_empty() {
        SketchTextFraction::validate(Some(&style.content), fractions).map_err(|e| e.to_string())?;
        return text_fraction_geometry::render(font, options, style, fractions, advance, width);
    }
    render_plain_uniform(font, options, &style.content, advance)
}

fn render_plain_uniform(
    font: &Font,
    options: &Options,
    content: &str,
    advance: f64,
) -> Result<topods::Shape, String> {
    let text = native_string(content)?;
    let natural = font.line_spacing();
    if advance == natural {
        return Ok(font.render_text_with(&text, options));
    }
    let (h, v) = (options.horizontal_alignment, options.vertical_alignment);
    let plan = font
        .plan_text(&text, h, v)
        .ok_or("sketch text line spacing: expected a native glyph plan")?;
    let adjusted = text_baselines::set_baseline_advance(plan, natural, advance)?;
    Ok(font.render_plan_with(&adjusted, options))
}

/// A text with fractions has its lines below or through the full width.
fn fraction_rules(
    style: &SketchTextStyle,
    font: &Font,
    letters: &topods::Shape,
) -> Result<Vec<[[f64; 2]; 2]>, String> {
    let heights = fraction_rule_heights(style, font);
    if !heights.iter().any(|(drawn, _)| *drawn) {
        return Ok(Vec::new());
    }
    let (low, high) = shape_x_span(letters)?;
    Ok(heights
        .into_iter()
        .filter(|(d, _)| *d)
        .map(|(_, y)| [[low, y], [high, y]])
        .collect())
}

fn fraction_rule_heights(style: &SketchTextStyle, font: &Font) -> [(bool, f64); 2] {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    [
        (runs.iter().any(|r| r.underline), font.underline_position()),
        (
            runs.iter().any(|r| r.strike_through),
            font.strikeout_position(),
        ),
    ]
}

fn shape_x_span(shape: &topods::Shape) -> Result<(f64, f64), String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false).map_err(|e| e.to_string())?;
    let [low, _, _, high, _, _] = bounds.get().map_err(|e| e.to_string())?;
    Ok((low, high))
}

/// The distance between two base lines.
fn baseline_advance(
    spacing: Option<&SketchTextLineSpacing>,
    natural: f64,
    scale: f64,
) -> Result<f64, String> {
    spacing.map_or(Ok(natural), |choice| {
        working_baseline_advance(choice, natural, scale)
    })
}

fn line_plan(font: &Font, text: &str) -> Result<Plan, String> {
    font.plan_text(&native_string(text)?, AlignX::Left, AlignY::Topfirstline)
        .ok_or_else(|| format!("layout of {text:?}: expected a native text plan"))
}

fn working_baseline_advance(
    spacing: &SketchTextLineSpacing,
    natural: f64,
    scale: f64,
) -> Result<f64, String> {
    [
        (TEXT_LINE_SPACING_ONE_AND_HALF, natural * 1.5),
        (TEXT_LINE_SPACING_DOUBLE, natural * 2.),
        (TEXT_LINE_SPACING_MULTIPLE, natural * spacing.value),
        (TEXT_LINE_SPACING_EXACTLY, spacing.value / scale),
    ]
    .into_iter()
    .find_map(|(mode, advance)| (spacing.mode == mode).then_some(advance))
    .ok_or_else(|| {
        format!(
            "sketch text spacing {:?}: expected an explicit baseline advance",
            spacing.mode
        )
    })
}

pub(super) fn native_string(value: &str) -> Result<String8, String> {
    let length = i32::try_from(value.len()).map_err(|_| {
        format!(
            "sketch text byte count {}: expected an i32 length",
            value.len()
        )
    })?;
    if value.contains('\0') {
        return Err("sketch text contains NUL: expected a UTF-8 string without NUL".into());
    }
    Ok(String8::from_unicode_units(value.as_bytes(), length))
}

fn horizontal_alignment(value: &str) -> Result<AlignX, String> {
    match value {
        "" | "left" => Ok(AlignX::Left),
        "center" => Ok(AlignX::Center),
        "right" => Ok(AlignX::Right),
        _ => Err(format!(
            "text alignment {value:?}: expected left, center or right"
        )),
    }
}

fn vertical_shift(shape: &topods::Shape, value: &str) -> Result<f64, String> {
    if value.is_empty() || value == "baseline" {
        return Ok(0.);
    }
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false).map_err(|cause| cause.to_string())?;
    let [_, min, _, _, max, _] = bounds.get().map_err(|cause| cause.to_string())?;
    match value {
        "lower" => Ok(-min),
        "middle" => Ok(-min.midpoint(max)),
        "upper" => Ok(-max),
        _ => Err(format!(
            "text alignment {value:?}: expected baseline, lower, middle or upper"
        )),
    }
}

#[derive(Clone, Copy)]
struct TextPlacement {
    anchor: [f64; 2],
    shift: f64,
    rotation: f64,
}

fn sample_glyph_edges(
    shape: &topods::Shape,
    placement: TextPlacement,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut edges = Explorer::new(shape, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| cause.to_string())?;
    let mut paths = Vec::new();
    while edges.more() {
        let samples = edge_samples(edges.current(), options)?;
        paths.push(place_samples(samples, placement)?);
        Explorer::next(&mut edges).map_err(|cause| cause.to_string())?;
    }
    if paths.is_empty() {
        return Err("sketch text shape has no edges: expected glyph outlines".into());
    }
    Ok(paths)
}

pub(super) fn edge_samples(
    edge: &topods::Shape,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<[f64; 2]>, String> {
    let edge = topods::edge(edge).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let samples = QuasiUniformDeflection::with_curve(
        &curve as &dyn Adaptor3dCurve,
        options.deflection,
        Shape::C1,
    )
    .map_err(|cause| cause.to_string())?;
    sampling::sampled_positions(&samples, options.maximum_curve_points)
}

fn place_samples(
    samples: Vec<[f64; 2]>,
    placement: TextPlacement,
) -> Result<Vec<[f64; 2]>, String> {
    let (sin, cos) = placement.rotation.sin_cos();
    let placed: Vec<_> = samples
        .into_iter()
        .map(|p| place_point(p, placement, sin, cos))
        .collect();
    if placed.iter().flatten().any(|c| !c.is_finite()) {
        return Err(
            "sketch text outline exceeded the working coordinate range: expected finite vertices"
                .into(),
        );
    }
    Ok(placed)
}

fn place_point([x, y]: [f64; 2], placement: TextPlacement, sin: f64, cos: f64) -> [f64; 2] {
    let y = y + placement.shift;
    [
        placement.anchor[0] + x * cos - y * sin,
        placement.anchor[1] + x * sin + y * cos,
    ]
}
