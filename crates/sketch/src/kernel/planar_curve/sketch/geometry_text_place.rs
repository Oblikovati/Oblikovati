// SPDX-License-Identifier: GPL-2.0-only
//! Placement of sampled Geometry Text glyphs along resolved lines and arcs.
use super::CharSample;
use crate::sketch::{GeometryTextDirection, GeometryTextPosition, SketchGeometryTextLayout};
use oblikovati_api::types::{SketchTextStyle, TEXT_ALIGN_CENTER, TEXT_ALIGN_RIGHT};

pub(super) struct ArcPath {
    pub(super) center: [f64; 2],
    pub(super) radius: f64,
    pub(super) start_angle: f64,
    pub(super) end_angle: f64,
    pub(super) sweep: f64,
}

pub(super) fn place_on_line(
    glyphs: &[CharSample],
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    p0: [f64; 2],
    p1: [f64; 2],
    working_scale: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let (origin, dir, up, len) = line_placement_frame(p0, p1, layout.direction)?;
    let offset_w = layout.offset_cm / working_scale;
    let max_h = glyphs.iter().map(|g| g.height).fold(0.0_f64, f64::max);
    let perp = match layout.position {
        GeometryTextPosition::First => -(offset_w + max_h),
        GeometryTextPosition::Second => offset_w,
    };
    let positions = horizontal_positions(glyphs, style, layout, len);
    Ok(map_line_glyphs(glyphs, &positions, origin, dir, up, perp))
}

type LinePlacementFrame = ([f64; 2], [f64; 2], [f64; 2], f64);

fn line_placement_frame(
    p0: [f64; 2],
    p1: [f64; 2],
    direction: GeometryTextDirection,
) -> Result<LinePlacementFrame, String> {
    let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= crate::tolerances::DIRECTION_TOL {
        return Err("geometry text line path has zero length".into());
    }
    let t = [dx / len, dy / len];
    let n_left = [-t[1], t[0]];
    let (origin, dir, up) = match direction {
        GeometryTextDirection::Forward => (p0, t, n_left),
        GeometryTextDirection::Reverse => (p1, [-t[0], -t[1]], [-n_left[0], -n_left[1]]),
    };
    Ok((origin, dir, up, len))
}

fn map_line_glyphs(
    glyphs: &[CharSample],
    positions: &[f64],
    origin: [f64; 2],
    dir: [f64; 2],
    up: [f64; 2],
    perp: f64,
) -> Vec<Vec<[f64; 2]>> {
    let mut paths = Vec::new();
    for (glyph, &s_start) in glyphs.iter().zip(positions) {
        for edge in &glyph.edges {
            paths.push(place_line_edge(edge, s_start, perp, origin, dir, up));
        }
    }
    paths
}

fn place_line_edge(
    edge: &[[f64; 2]],
    s_start: f64,
    perp: f64,
    origin: [f64; 2],
    dir: [f64; 2],
    up: [f64; 2],
) -> Vec<[f64; 2]> {
    edge.iter()
        .map(|&[lx, ly]| {
            let (s, n) = (s_start + lx, perp + ly);
            [
                origin[0] + s * dir[0] + n * up[0],
                origin[1] + s * dir[1] + n * up[1],
            ]
        })
        .collect()
}

pub(super) fn place_on_arc(
    glyphs: &[CharSample],
    layout: &SketchGeometryTextLayout,
    arc: &ArcPath,
    working_scale: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let (a_base, step_sign, r_base) = arc_placement_basis(arc, layout, working_scale);
    let positions = arc_positions(glyphs, layout, arc.radius * arc.sweep.abs());
    let mut paths = Vec::new();
    for (glyph, s_start) in glyphs.iter().zip(positions) {
        let shift = layout.start_angle_rad + (s_start + glyph.width * 0.5) / arc.radius;
        let theta = a_base + step_sign * shift;
        let pose = (arc.center, r_base, theta, step_sign, layout.position);
        append_arc_glyph(&mut paths, glyph, pose);
    }
    Ok(paths)
}

fn arc_placement_basis(
    arc: &ArcPath,
    layout: &SketchGeometryTextLayout,
    working_scale: f64,
) -> (f64, f64, f64) {
    let (a_base, step_sign) = match layout.direction {
        GeometryTextDirection::Forward => (arc.start_angle, arc.sweep.signum()),
        GeometryTextDirection::Reverse => (arc.end_angle, -arc.sweep.signum()),
    };
    let offset_w = layout.offset_cm / working_scale;
    let r_base = match layout.position {
        GeometryTextPosition::First => arc.radius + offset_w,
        GeometryTextPosition::Second => (arc.radius - offset_w).max(0.05),
    };
    (a_base, step_sign, r_base)
}

fn append_arc_glyph(
    paths: &mut Vec<Vec<[f64; 2]>>,
    glyph: &CharSample,
    (center, r_base, theta, step_sign, position): ([f64; 2], f64, f64, f64, GeometryTextPosition),
) {
    let (sin, cos) = theta.sin_cos();
    let anchor = [center[0] + r_base * cos, center[1] + r_base * sin];
    let dir = [-step_sign * sin, step_sign * cos];
    let up = match position {
        GeometryTextPosition::First => [cos, sin],
        GeometryTextPosition::Second => [-cos, -sin],
    };
    for edge in &glyph.edges {
        paths.push(place_arc_edge(edge, glyph.width, anchor, dir, up));
    }
}

fn place_arc_edge(
    edge: &[[f64; 2]],
    width: f64,
    anchor: [f64; 2],
    dir: [f64; 2],
    up: [f64; 2],
) -> Vec<[f64; 2]> {
    edge.iter()
        .map(|&[lx, ly]| {
            let cx = lx - width * 0.5;
            [
                anchor[0] + cx * dir[0] + ly * up[0],
                anchor[1] + cx * dir[1] + ly * up[1],
            ]
        })
        .collect()
}

fn horizontal_positions(
    glyphs: &[CharSample],
    style: &SketchTextStyle,
    layout: &SketchGeometryTextLayout,
    span: f64,
) -> Vec<f64> {
    if layout.fit_to_path && glyphs.len() > 1 {
        return advance_positions(glyphs, 0.0, fit_gap(glyphs, span));
    }
    let gap = default_gap(glyphs, layout.stretch_percent);
    let total_w: f64 =
        glyphs.iter().map(|g| g.width).sum::<f64>() + gap * glyphs.len().saturating_sub(1) as f64;
    let s0 = aligned_start(style, span, total_w);
    advance_positions(glyphs, s0, gap)
}

fn aligned_start(style: &SketchTextStyle, span: f64, total_w: f64) -> f64 {
    if style.h_align == TEXT_ALIGN_CENTER {
        (span - total_w) * 0.5
    } else if style.h_align == TEXT_ALIGN_RIGHT {
        span - total_w
    } else {
        0.0
    }
}

fn arc_positions(
    glyphs: &[CharSample],
    layout: &SketchGeometryTextLayout,
    arc_len: f64,
) -> Vec<f64> {
    let gap = if layout.fit_to_path && glyphs.len() > 1 {
        fit_gap(glyphs, arc_len)
    } else {
        default_gap(glyphs, layout.stretch_percent)
    };
    advance_positions(glyphs, 0.0, gap)
}

fn fit_gap(glyphs: &[CharSample], span: f64) -> f64 {
    let total_w: f64 = glyphs.iter().map(|g| g.width).sum();
    ((span - total_w) / (glyphs.len() - 1) as f64).max(0.0)
}

fn default_gap(glyphs: &[CharSample], stretch_percent: f64) -> f64 {
    let scale = (stretch_percent / 100.0).max(0.01);
    let avg_em = glyphs.first().map_or(0.3, |g| g.em);
    avg_em * 0.14 * scale
}

fn advance_positions(glyphs: &[CharSample], start: f64, gap: f64) -> Vec<f64> {
    let mut cursor = start;
    glyphs
        .iter()
        .map(|g| {
            let s = cursor;
            cursor += g.width + gap;
            s
        })
        .collect()
}
