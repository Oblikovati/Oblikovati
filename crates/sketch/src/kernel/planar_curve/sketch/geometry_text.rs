// SPDX-License-Identifier: GPL-2.0-only
//! Sample and pick path-bound Geometry Text along sketch lines and arcs.
use super::{
    SketchSamplingOptionsV1, sampling,
    text_outline::{edge_samples, native_string, resolve_sketch_font},
};
use crate::sketch::{
    GeometryTextDirection, GeometryTextPosition, SketchGeometryTextLayout, SketchReadIndex,
    sketch_text_width_factor,
};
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
use oblikovati_api::types::{SketchTextStyle, TEXT_ALIGN_CENTER, TEXT_ALIGN_RIGHT};
use std::f64::consts::TAU;

struct CharSample {
    edges: Vec<Vec<[f64; 2]>>,
    width: f64,
    height: f64,
    em: f64,
}

enum ResolvedPath {
    Line {
        p0: [f64; 2],
        p1: [f64; 2],
    },
    Arc {
        center: [f64; 2],
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        sweep: f64,
    },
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
    match path {
        ResolvedPath::Line { p0, p1 } => {
            place_on_line(&glyphs, style, layout, p0, p1, options.working_scale)
        }
        ResolvedPath::Arc {
            center,
            radius,
            start_angle,
            end_angle,
            sweep,
        } => place_on_arc(
            &glyphs,
            layout,
            center,
            radius,
            start_angle,
            end_angle,
            sweep,
            options.working_scale,
        ),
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
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    if !radius.is_finite() || radius <= crate::tolerances::DIRECTION_TOL {
        return Err("geometry text arc path has degenerate radius".into());
    }
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep = arc_path_sweep(start_angle, end_angle, arc.counter_clockwise);
    Ok(ResolvedPath::Arc {
        center,
        radius,
        start_angle,
        end_angle,
        sweep,
    })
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
    let width_factor = if layout.fit_to_path {
        1.0
    } else {
        sketch_text_width_factor(layout.stretch_percent).ok_or_else(|| {
            format!(
                "geometry text stretch {:?}: expected positive percentage",
                layout.stretch_percent
            )
        })?
    };
    let mut out = Vec::new();
    for (idx, ch) in style.content.chars().enumerate() {
        let idx_u32 = u32::try_from(idx).unwrap_or(u32::MAX);
        let family = char_family(style, layout, idx_u32);
        let height_cm = char_height_cm(style, layout, idx_u32);
        let em = height_cm / options.working_scale;
        if !em.is_finite() || em <= 0.0 {
            return Err(format!(
                "geometry text size {height_cm:?}: expected positive cm"
            ));
        }
        if ch.is_whitespace() {
            out.push(CharSample {
                edges: Vec::new(),
                width: em * 0.35 * f64::from(width_factor),
                height: em,
                em,
            });
            continue;
        }
        let (bold, italic, underline, strike) = char_flags(style, idx_u32);
        let aspect = match (bold, italic) {
            (false, false) => FontFontAspect::Regular,
            (true, false) => FontFontAspect::Bold,
            (false, true) => FontFontAspect::Italic,
            (true, true) => FontFontAspect::BoldItalic,
        };
        let font = resolve_sketch_font(family, aspect, em)?;
        if !font.set_width_scaling(width_factor) {
            return Err(format!(
                "geometry text stretch {}: native font declined width factor",
                layout.stretch_percent
            ));
        }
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
        out.push(extract_char_sample(&shape, em, underline, strike, options)?);
    }
    Ok(out)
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
    let [min_x, min_y, _, max_x, max_y, _] = bounds.get().map_err(|e| e.to_string())?;
    let (width, height) = ((max_x - min_x).max(em * 0.2), (max_y - min_y).max(em * 0.2));
    let mut edges = collect_glyph_edges(shape, [min_x, min_y], options)?;
    if underline {
        edges.push(vec![[0.0, -em * 0.12], [width, -em * 0.12]]);
    }
    if strike {
        edges.push(vec![[0.0, height * 0.5], [width, height * 0.5]]);
    }
    Ok(CharSample {
        edges,
        width,
        height,
        em,
    })
}

fn collect_glyph_edges(
    shape: &topods::Shape,
    [min_x, min_y]: [f64; 2],
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut edges = Vec::new();
    let mut explorer =
        Explorer::new(shape, ShapeEnum::Edge, ShapeEnum::Shape).map_err(|e| e.to_string())?;
    while explorer.more() {
        let raw = edge_samples(explorer.current(), options)?;
        edges.push(
            raw.into_iter()
                .map(|[x, y]| [x - min_x, y - min_y])
                .collect(),
        );
        Explorer::next(&mut explorer).map_err(|e| e.to_string())?;
    }
    Ok(edges)
}

fn place_on_line(
    glyphs: &[CharSample],
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    p0: [f64; 2],
    p1: [f64; 2],
    working_scale: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= crate::tolerances::DIRECTION_TOL {
        return Err("geometry text line path has zero length".into());
    }
    let t = [dx / len, dy / len];
    let n_left = [-t[1], t[0]];
    let (origin, dir, up) = match layout.direction {
        GeometryTextDirection::Forward => (p0, t, n_left),
        GeometryTextDirection::Reverse => (p1, [-t[0], -t[1]], [-n_left[0], -n_left[1]]),
    };
    let offset_w = layout.offset_cm / working_scale;
    let max_h = glyphs.iter().map(|g| g.height).fold(0.0_f64, f64::max);
    let perp = match layout.position {
        GeometryTextPosition::First => -(offset_w + max_h),
        GeometryTextPosition::Second => offset_w,
    };
    let positions = horizontal_positions(glyphs, style, layout, len);
    let mut paths = Vec::new();
    for (glyph, s_start) in glyphs.iter().zip(positions) {
        for edge in &glyph.edges {
            let placed = edge
                .iter()
                .map(|&[lx, ly]| {
                    let s = s_start + lx;
                    let n = perp + ly;
                    [
                        origin[0] + s * dir[0] + n * up[0],
                        origin[1] + s * dir[1] + n * up[1],
                    ]
                })
                .collect();
            paths.push(placed);
        }
    }
    Ok(paths)
}

#[allow(clippy::too_many_arguments)]
fn place_on_arc(
    glyphs: &[CharSample],
    layout: &SketchGeometryTextLayout,
    center: [f64; 2],
    radius: f64,
    start_angle: f64,
    end_angle: f64,
    sweep: f64,
    working_scale: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let arc_len = radius * sweep.abs();
    let (a_base, step_sign) = match layout.direction {
        GeometryTextDirection::Forward => (start_angle, sweep.signum()),
        GeometryTextDirection::Reverse => (end_angle, -sweep.signum()),
    };
    let offset_w = layout.offset_cm / working_scale;
    let r_base = match layout.position {
        GeometryTextPosition::First => radius + offset_w,
        GeometryTextPosition::Second => (radius - offset_w).max(0.05),
    };
    let positions = arc_positions(glyphs, layout, arc_len);
    let mut paths = Vec::new();
    for (glyph, s_start) in glyphs.iter().zip(positions) {
        let s_mid = s_start + glyph.width * 0.5;
        let theta = a_base + step_sign * (layout.start_angle_rad + s_mid / radius);
        let (sin, cos) = theta.sin_cos();
        let anchor = [center[0] + r_base * cos, center[1] + r_base * sin];
        let dir = [-step_sign * sin, step_sign * cos];
        let up = match layout.position {
            GeometryTextPosition::First => [cos, sin],
            GeometryTextPosition::Second => [-cos, -sin],
        };
        for edge in &glyph.edges {
            let placed = edge
                .iter()
                .map(|&[lx, ly]| {
                    let cx = lx - glyph.width * 0.5;
                    [
                        anchor[0] + cx * dir[0] + ly * up[0],
                        anchor[1] + cx * dir[1] + ly * up[1],
                    ]
                })
                .collect();
            paths.push(placed);
        }
    }
    Ok(paths)
}

fn horizontal_positions(
    glyphs: &[CharSample],
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    span: f64,
) -> Vec<f64> {
    if layout.fit_to_path && glyphs.len() > 1 {
        let total_w: f64 = glyphs.iter().map(|g| g.width).sum();
        let gap = ((span - total_w) / (glyphs.len() - 1) as f64).max(0.0);
        let mut cursor = 0.0;
        return glyphs
            .iter()
            .map(|g| {
                let s = cursor;
                cursor += g.width + gap;
                s
            })
            .collect();
    }
    let scale = (layout.stretch_percent / 100.0).max(0.01);
    let avg_em = glyphs.first().map_or(0.3, |g| g.em);
    let gap = avg_em * 0.14 * scale;
    let total_w: f64 =
        glyphs.iter().map(|g| g.width).sum::<f64>() + gap * glyphs.len().saturating_sub(1) as f64;
    let s0 = if style.h_align == TEXT_ALIGN_CENTER {
        (span - total_w) * 0.5
    } else if style.h_align == TEXT_ALIGN_RIGHT {
        span - total_w
    } else {
        0.0
    };
    let mut cursor = s0;
    glyphs
        .iter()
        .map(|g| {
            let s = cursor;
            cursor += g.width + gap;
            s
        })
        .collect()
}

fn arc_positions(
    glyphs: &[CharSample],
    layout: &SketchGeometryTextLayout,
    arc_len: f64,
) -> Vec<f64> {
    if layout.fit_to_path && glyphs.len() > 1 {
        let total_w: f64 = glyphs.iter().map(|g| g.width).sum();
        let gap = ((arc_len - total_w) / (glyphs.len() - 1) as f64).max(0.0);
        let mut cursor = 0.0;
        return glyphs
            .iter()
            .map(|g| {
                let s = cursor;
                cursor += g.width + gap;
                s
            })
            .collect();
    }
    let scale = (layout.stretch_percent / 100.0).max(0.01);
    let avg_em = glyphs.first().map_or(0.3, |g| g.em);
    let gap = avg_em * 0.14 * scale;
    let mut cursor = 0.0;
    glyphs
        .iter()
        .map(|g| {
            let s = cursor;
            cursor += g.width + gap;
            s
        })
        .collect()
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
