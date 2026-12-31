// SPDX-License-Identifier: GPL-2.0-only
//! Sample and pick path-bound Geometry Text along sketch lines and arcs.
#[path = "geometry_text_place.rs"]
mod place;
use self::place::{ArcPath, place_on_arc, place_on_line};
use super::{
    SketchSamplingOptionsV1, sampling,
    text_outline::{edge_samples, native_string, resolve_sketch_font},
};
use crate::sketch::{SketchGeometryTextLayout, SketchReadIndex, sketch_text_width_factor};
use martensite_tkbrep::{topexp::Explorer, topods};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tkservice::{
    font::FontFontAspect,
    graphic3d::{
        Graphic3dHorizontalTextAlignment as AlignX, Graphic3dVerticalTextAlignment as AlignY,
    },
};
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use martensite_tkv3d::std_prs::StdPrsBRepFontTextOptions;
use oblikovati_api::types::SketchTextStyle;
use std::f64::consts::TAU;

/// One letter. Its base line is at zero, thus all letters of a text stand on one line.
struct CharSample {
    edges: Vec<Vec<[f64; 2]>>,
    width: f64,
    /// The top of the letter above its base line.
    height: f64,
    em: f64,
}

enum ResolvedPath {
    Line { p0: [f64; 2], p1: [f64; 2] },
    Arc(ArcPath),
}

/// Derive glyph edge polylines for Geometry Text placed along its referenced line or arc.
pub fn sample_geometry_text(
    index: &SketchReadIndex<'_>,
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    sampling::require_sampling_options(options)?;
    if style.content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let path = resolve_path(index, layout)?;
    let glyphs = sample_characters(style, layout, options)?;
    if glyphs.is_empty() {
        return Ok(Vec::new());
    }
    place_glyphs_on_path(path, &glyphs, style, layout, options.working_scale)
}

fn place_glyphs_on_path(
    path: ResolvedPath,
    glyphs: &[CharSample],
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    working_scale: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    match path {
        ResolvedPath::Line { p0, p1 } => {
            place_on_line(glyphs, style, layout, p0, p1, working_scale)
        }
        ResolvedPath::Arc(arc) => place_on_arc(glyphs, (style, layout), &arc, working_scale),
    }
}

fn resolve_path(
    index: &SketchReadIndex<'_>,
    layout: &SketchGeometryTextLayout,
) -> Result<ResolvedPath, String> {
    match index.entity(layout.path).map_err(|e| e.to_string())? {
        crate::sketch::OwnedSketchGeometry::Line(line) => resolve_line_path(index, line),
        crate::sketch::OwnedSketchGeometry::Arc(arc) => resolve_arc_path(index, arc),
        _ => Err(format!(
            "geometry text path {:?}: expected a sketch line or arc",
            layout.path
        )),
    }
}

fn resolve_line_path(
    index: &SketchReadIndex<'_>,
    line: crate::sketch::SketchLine2D,
) -> Result<ResolvedPath, String> {
    let p0 = index
        .point(line.endpoints[0])
        .map_err(|e| e.to_string())?
        .position;
    let p1 = index
        .point(line.endpoints[1])
        .map_err(|e| e.to_string())?
        .position;
    Ok(ResolvedPath::Line { p0, p1 })
}

fn resolve_arc_path(
    index: &SketchReadIndex<'_>,
    arc: crate::sketch::SketchArc2D,
) -> Result<ResolvedPath, String> {
    let center = index.point(arc.center).map_err(|e| e.to_string())?.position;
    let start = index.point(arc.start).map_err(|e| e.to_string())?.position;
    let end = index.point(arc.end).map_err(|e| e.to_string())?.position;
    build_arc_path(center, start, end, arc.counter_clockwise).map(ResolvedPath::Arc)
}

fn build_arc_path(
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    ccw: bool,
) -> Result<ArcPath, String> {
    let radius = arc_path_radius(center, start)?;
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep = arc_path_sweep(start_angle, end_angle, ccw);
    Ok(ArcPath {
        center,
        radius,
        start_angle,
        end_angle,
        sweep,
    })
}

fn arc_path_radius(center: [f64; 2], start: [f64; 2]) -> Result<f64, String> {
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    if !radius.is_finite() || radius <= crate::tolerances::DIRECTION_TOL {
        return Err("geometry text arc path has degenerate radius".into());
    }
    Ok(radius)
}

fn arc_path_sweep(start_angle: f64, end_angle: f64, ccw: bool) -> f64 {
    if ccw {
        let d = (end_angle - start_angle).rem_euclid(TAU);
        if d <= crate::tolerances::DIRECTION_TOL {
            TAU
        } else {
            d
        }
    } else {
        let d = (start_angle - end_angle).rem_euclid(TAU);
        if d <= crate::tolerances::DIRECTION_TOL {
            -TAU
        } else {
            -d
        }
    }
}

fn sample_characters(
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<CharSample>, String> {
    let width_factor = resolve_width_factor(layout)?;
    style
        .content
        .chars()
        .enumerate()
        .map(|(idx, ch)| sample_one_character(style, layout, idx, ch, width_factor, options))
        .collect()
}

fn resolve_width_factor(layout: &SketchGeometryTextLayout) -> Result<f32, String> {
    if layout.fit_to_path {
        return Ok(1.0);
    }
    sketch_text_width_factor(layout.stretch_percent).ok_or_else(|| {
        format!(
            "geometry text stretch {:?}: expected positive percentage",
            layout.stretch_percent
        )
    })
}

fn sample_one_character(
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    idx: usize,
    ch: char,
    width_factor: f32,
    options: SketchSamplingOptionsV1,
) -> Result<CharSample, String> {
    let idx_u32 = u32::try_from(idx).unwrap_or(u32::MAX);
    let em = resolve_char_em(style, layout, idx_u32, options.working_scale)?;
    if ch.is_whitespace() {
        return Ok(whitespace_char_sample(em, width_factor));
    }
    sample_visible_character(style, layout, idx_u32, ch, em, width_factor, options)
}

fn sample_visible_character(
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    idx_u32: u32,
    ch: char,
    em: f64,
    width_factor: f32,
    options: SketchSamplingOptionsV1,
) -> Result<CharSample, String> {
    let (bold, italic, underline, strike) = char_flags(style, idx_u32);
    let family = char_family(style, layout, idx_u32);
    let stretch = layout.stretch_percent;
    let shape = render_glyph_shape(family, ch, em, width_factor, (bold, italic), stretch)?;
    extract_char_sample(&shape, em, underline, strike, options)
}

fn resolve_char_em(
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    idx_u32: u32,
    working_scale: f64,
) -> Result<f64, String> {
    let height_cm = char_height_cm(style, layout, idx_u32);
    let em = height_cm / working_scale;
    if !em.is_finite() || em <= 0.0 {
        return Err(format!(
            "geometry text size {height_cm:?}: expected positive cm"
        ));
    }
    Ok(em)
}

fn whitespace_char_sample(em: f64, width_factor: f32) -> CharSample {
    CharSample {
        edges: Vec::new(),
        width: em * 0.35 * f64::from(width_factor),
        height: em,
        em,
    }
}

fn render_glyph_shape(
    family: &str,
    ch: char,
    em: f64,
    width_factor: f32,
    (bold, italic): (bool, bool),
    stretch_percent: f64,
) -> Result<topods::Shape, String> {
    let font = resolve_sketch_font(family, glyph_aspect(bold, italic), em)?;
    if !font.set_width_scaling(width_factor) {
        return Err(format!(
            "geometry text stretch {stretch_percent}: native font declined width factor"
        ));
    }
    render_char_with_font(&font, family, ch)
}

fn render_char_with_font(
    font: &martensite_tkv3d::std_prs::StdPrsBRepFont,
    family: &str,
    ch: char,
) -> Result<topods::Shape, String> {
    let mut buf = [0u8; 4];
    let text = native_string(ch.encode_utf8(&mut buf))?;
    let text_opts = StdPrsBRepFontTextOptions {
        horizontal_alignment: AlignX::Left,
        vertical_alignment: AlignY::Topfirstline,
        ..Default::default()
    };
    let shape = font.render_text_with(&text, &text_opts);
    if shape.is_null() {
        return Err(format!(
            "geometry text glyph {ch:?} in font {family:?}: null shape"
        ));
    }
    Ok(shape)
}

fn glyph_aspect(bold: bool, italic: bool) -> FontFontAspect {
    match (bold, italic) {
        (false, false) => FontFontAspect::Regular,
        (true, false) => FontFontAspect::Bold,
        (false, true) => FontFontAspect::Italic,
        (true, true) => FontFontAspect::BoldItalic,
    }
}

fn extract_char_sample(
    shape: &topods::Shape,
    em: f64,
    underline: bool,
    strike: bool,
    options: SketchSamplingOptionsV1,
) -> Result<CharSample, String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false).map_err(|e| e.to_string())?;
    let [min_x, _, _, max_x, max_y, _] = bounds.get().map_err(|e| e.to_string())?;
    let (width, height) = ((max_x - min_x).max(em * 0.2), max_y.max(em * 0.2));
    let mut edges = collect_glyph_edges(shape, min_x, options)?;
    append_char_decorations(&mut edges, width, height, em, underline, strike);
    Ok(CharSample {
        edges,
        width,
        height,
        em,
    })
}

fn append_char_decorations(
    edges: &mut Vec<Vec<[f64; 2]>>,
    width: f64,
    height: f64,
    em: f64,
    underline: bool,
    strike: bool,
) {
    if underline {
        edges.push(vec![[0.0, -em * 0.12], [width, -em * 0.12]]);
    }
    if strike {
        edges.push(vec![[0.0, height * 0.5], [width, height * 0.5]]);
    }
}

fn collect_glyph_edges(
    shape: &topods::Shape,
    min_x: f64,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut edges = Vec::new();
    let mut explorer =
        Explorer::new(shape, ShapeEnum::Edge, ShapeEnum::Shape).map_err(|e| e.to_string())?;
    while explorer.more() {
        let raw = edge_samples(explorer.current(), options)?;
        edges.push(raw.into_iter().map(|[x, y]| [x - min_x, y]).collect());
        Explorer::next(&mut explorer).map_err(|e| e.to_string())?;
    }
    Ok(edges)
}

fn char_family<'a>(
    style: &'a SketchTextStyle,
    layout: &'a SketchGeometryTextLayout,
    idx: u32,
) -> &'a str {
    layout
        .character_runs
        .iter()
        .find(|r| r.start <= idx && idx < r.end)
        .and_then(|r| r.family.as_deref())
        .unwrap_or(&style.family)
}

fn char_height_cm(style: &SketchTextStyle, layout: &SketchGeometryTextLayout, idx: u32) -> f64 {
    layout
        .character_runs
        .iter()
        .find(|r| r.start <= idx && idx < r.end)
        .and_then(|r| r.height_cm)
        .unwrap_or(style.height)
}

fn char_flags(style: &SketchTextStyle, idx: u32) -> (bool, bool, bool, bool) {
    style
        .formatting_runs
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|r| r.start <= idx && idx < r.end)
        .map_or((false, false, false, false), |r| {
            (r.bold, r.italic, r.underline, r.strike_through)
        })
}
