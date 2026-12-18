// SPDX-License-Identifier: GPL-2.0-only
//! Extracted 2D sheet-space view geometry (segments, arcs/circles, polylines) for wire handlers.

use crate::{
    codec::SavedDrawingLine,
    model::{DrawingBaseViewDefinition, DrawingViewSketchEntity},
    projection::DrawingProjectionService,
    tolerances::{GEOM_EPS, NORM_EPS},
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use std::f64::consts::{PI, TAU};

const COLLINEAR_TOL_MM: f64 = 1.0e-3; // tol:sheet-collinearity — 1 um straight-polyline recognition floor
const ARC_FIT_ABS_TOL_MM: f64 = 5.0e-2; // tol:arc-recognition — 0.05 mm sampled-arc circle fit floor
const ARC_FIT_REL_TOL: f64 = 2.0e-2; // tol:arc-recognition — 2% relative chord-deflection circle fit tolerance
const HOLE_DEDUP_TOL_MM: f64 = 1.0e-2; // tol:coincident-center — 0.01 mm projected circle deduplication window

/// A straight 2D segment in sheet millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ViewSegment {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub hidden: bool,
}

impl ViewSegment {
    pub(super) fn length(self) -> f64 {
        (self.end[0] - self.start[0]).hypot(self.end[1] - self.start[1])
    }

    pub(super) fn midpoint(self) -> [f64; 2] {
        [
            (self.start[0] + self.end[0]) * 0.5,
            (self.start[1] + self.end[1]) * 0.5,
        ]
    }

    pub(super) fn unit_dir(self) -> Option<[f64; 2]> {
        let dx = self.end[0] - self.start[0];
        let dy = self.end[1] - self.start[1];
        let len = dx.hypot(dy);
        (len > GEOM_EPS).then_some([dx / len, dy / len])
    }

    pub(super) fn distance_to_point(self, pt: [f64; 2]) -> f64 {
        let ab = [self.end[0] - self.start[0], self.end[1] - self.start[1]];
        let ap = [pt[0] - self.start[0], pt[1] - self.start[1]];
        let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
        if len_sq <= NORM_EPS {
            return ap[0].hypot(ap[1]);
        }
        let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / len_sq).clamp(0.0, 1.0);
        let proj = [self.start[0] + t * ab[0], self.start[1] + t * ab[1]];
        (pt[0] - proj[0]).hypot(pt[1] - proj[1])
    }
}

/// A circular arc or full circle in sheet millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ViewArc {
    pub center_mm: [f64; 2],
    pub radius_mm: f64,
    pub start_angle_rad: f64,
    pub sweep_rad: f64,
    pub is_full_circle: bool,
    pub ccw: bool,
    pub hidden: bool,
}

impl ViewArc {
    pub(super) fn distance_to_point(self, pt: [f64; 2]) -> f64 {
        let dist = (pt[0] - self.center_mm[0]).hypot(pt[1] - self.center_mm[1]);
        (dist - self.radius_mm).abs()
    }

    pub(super) fn arc_length_mm(self) -> f64 {
        self.radius_mm * self.sweep_rad
    }

    pub(super) fn centroid_mm(self) -> [f64; 2] {
        if self.is_full_circle || self.sweep_rad <= GEOM_EPS {
            return self.center_mm;
        }
        let half = self.sweep_rad * 0.5;
        let mid_angle = self.start_angle_rad + half;
        let offset = self.radius_mm * (half.sin() / half);
        [
            self.center_mm[0] + offset * mid_angle.cos(),
            self.center_mm[1] + offset * mid_angle.sin(),
        ]
    }
}

/// Extracted 2D sheet-space curves of one drawing view.
#[derive(Clone, Debug, Default)]
pub(super) struct ViewGeometry {
    pub segments: Vec<ViewSegment>,
    pub arcs: Vec<ViewArc>,
    pub polylines: Vec<SavedDrawingLine>,
}

/// Extract all 2D curves (projected part HLR, draft box, and view sketches) in sheet mm.
pub(super) fn extract_view_geometry(
    view: &DrawingBaseViewDefinition,
    source_part: Option<&EvaluatedPart>,
) -> Result<ViewGeometry, DomainError> {
    let mut geom = ViewGeometry::default();
    if let Some([w, h]) = view.draft_size_mm {
        push_rect_segments(&mut geom.segments, view.center_x_mm, view.center_y_mm, w, h);
    } else if let Some(part) = source_part {
        let projected = DrawingProjectionService::project_part(view, part)?;
        for line in projected.lines {
            classify_projected_line(line, &mut geom);
        }
    }
    append_view_sketches(view, &mut geom);
    Ok(geom)
}

/// Compute the length-weighted centroid of all curves in `geom`, falling back to vertex bounds.
pub(super) fn view_centroid_mm(geom: &ViewGeometry, fallback: [f64; 2]) -> [f64; 2] {
    let mut acc = [0.0_f64; 3]; // [sum_x, sum_y, total_len]
    for seg in &geom.segments {
        accumulate_weighted(&mut acc, seg.midpoint(), seg.length());
    }
    for arc in &geom.arcs {
        accumulate_weighted(&mut acc, arc.centroid_mm(), arc.arc_length_mm());
    }
    for poly in &geom.polylines {
        accumulate_polyline(&mut acc, &poly.points);
    }
    if acc[2] > GEOM_EPS {
        return [acc[0] / acc[2], acc[1] / acc[2]];
    }
    vertex_bounds_center(geom).unwrap_or(fallback)
}

/// Return deduplicated circular/arc curves (coincident projections merged once).
pub(super) fn unique_arcs(geom: &ViewGeometry) -> Vec<ViewArc> {
    let mut out: Vec<ViewArc> = Vec::new();
    for &arc in &geom.arcs {
        let dup = out.iter().any(|e| {
            (e.center_mm[0] - arc.center_mm[0]).hypot(e.center_mm[1] - arc.center_mm[1])
                <= HOLE_DEDUP_TOL_MM
                && (e.radius_mm - arc.radius_mm).abs() <= HOLE_DEDUP_TOL_MM
        });
        if !dup {
            out.push(arc);
        }
    }
    out
}

/// Return all straight segments including consecutive segments from non-circular polylines.
pub(super) fn all_straight_segments(geom: &ViewGeometry) -> Vec<ViewSegment> {
    let mut out = geom.segments.clone();
    for poly in &geom.polylines {
        for pair in poly.points.windows(2) {
            out.push(ViewSegment {
                start: pair[0],
                end: pair[1],
                hidden: poly.hidden,
            });
        }
    }
    out
}

/// Resolve an explicit edge reference key (e.g. `"e1"`, `"e2"`, or `"0"`) to an index in `0..len`.
/// Returns `None` for unknown or out-of-range keys without wrapping or hashing.
pub(super) fn resolve_key_index(key: &str, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let trimmed = key.trim();
    if let Ok(zero_based) = trimmed.parse::<usize>() {
        return (zero_based < len).then_some(zero_based);
    }
    let digits = trimmed
        .trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == ':' || c == '_' || c == '-');
    let one_based = (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse::<usize>().ok())
        .flatten()?;
    (1..=len).contains(&one_based).then(|| one_based - 1)
}

/// Emit the four CCW perimeter segments of an axis-aligned rectangle centered at `(cx, cy)`.
pub(super) fn rect_corner_segments(cx: f64, cy: f64, w: f64, h: f64) -> [([f64; 2], [f64; 2]); 4] {
    let (hw, hh) = (w * 0.5, h * 0.5);
    let c = [
        [cx - hw, cy - hh],
        [cx + hw, cy - hh],
        [cx + hw, cy + hh],
        [cx - hw, cy + hh],
    ];
    [0, 1, 2, 3].map(|i| (c[i], c[(i + 1) % 4]))
}

fn push_rect_segments(out: &mut Vec<ViewSegment>, cx: f64, cy: f64, w: f64, h: f64) {
    for (start, end) in rect_corner_segments(cx, cy, w, h) {
        out.push(ViewSegment {
            start,
            end,
            hidden: false,
        });
    }
}

fn append_view_sketches(view: &DrawingBaseViewDefinition, geom: &mut ViewGeometry) {
    let origin = [view.center_x_mm, view.center_y_mm];
    for sketch in &view.sketches {
        for entity in &sketch.entities {
            append_sketch_entity(origin, entity, geom);
        }
    }
}

fn append_sketch_entity(o: [f64; 2], entity: &DrawingViewSketchEntity, geom: &mut ViewGeometry) {
    use DrawingViewSketchEntity as E;
    match *entity {
        E::Line {
            start_mm: s,
            end_mm: e,
        } => geom.segments.push(ViewSegment {
            start: [o[0] + s[0], o[1] + s[1]],
            end: [o[0] + e[0], o[1] + e[1]],
            hidden: false,
        }),
        E::Circle {
            center_mm: c,
            radius_mm,
        } => {
            geom.arcs
                .push(full_circle_arc([o[0] + c[0], o[1] + c[1]], radius_mm));
        }
        E::Rectangle { min_mm, max_mm } => push_sketch_rect(&mut geom.segments, o, min_mm, max_mm),
    }
}

fn full_circle_arc(center_mm: [f64; 2], radius_mm: f64) -> ViewArc {
    ViewArc {
        center_mm,
        radius_mm,
        start_angle_rad: 0.0,
        sweep_rad: TAU,
        is_full_circle: true,
        ccw: true,
        hidden: false,
    }
}

fn push_sketch_rect(out: &mut Vec<ViewSegment>, origin: [f64; 2], min: [f64; 2], max: [f64; 2]) {
    let cx = origin[0] + (min[0] + max[0]) * 0.5;
    let cy = origin[1] + (min[1] + max[1]) * 0.5;
    push_rect_segments(
        out,
        cx,
        cy,
        (max[0] - min[0]).abs(),
        (max[1] - min[1]).abs(),
    );
}

fn classify_projected_line(line: SavedDrawingLine, geom: &mut ViewGeometry) {
    if line.points.len() < 2 {
        return;
    }
    if line.points.len() == 2 || is_collinear(&line.points) {
        if let (Some(&start), Some(&end)) = (line.points.first(), line.points.last()) {
            geom.segments.push(ViewSegment {
                start,
                end,
                hidden: line.hidden,
            });
        }
        return;
    }
    if let Some(arc) = try_fit_arc(&line.points, line.hidden) {
        geom.arcs.push(arc);
        return;
    }
    geom.polylines.push(line);
}

fn is_collinear(points: &[[f64; 2]]) -> bool {
    let (Some(&a), Some(&b)) = (points.first(), points.last()) else {
        return false;
    };
    let seg = ViewSegment {
        start: a,
        end: b,
        hidden: false,
    };
    if seg.length() <= GEOM_EPS {
        return false;
    }
    points
        .iter()
        .all(|&p| seg.distance_to_point(p) <= COLLINEAR_TOL_MM)
}

fn try_fit_arc(points: &[[f64; 2]], hidden: bool) -> Option<ViewArc> {
    if points.len() < 4 {
        return None;
    }
    let (first, last) = (*points.first()?, *points.last()?);
    let closed = (first[0] - last[0]).hypot(first[1] - last[1]) <= ARC_FIT_ABS_TOL_MM;
    let (p1, p2) = sample_circle_pair(points, closed, last);
    let (center, radius) = circumcircle(first, p1, p2)?;
    let tol = (radius * ARC_FIT_REL_TOL).max(ARC_FIT_ABS_TOL_MM);
    let ok = points
        .iter()
        .all(|p| ((p[0] - center[0]).hypot(p[1] - center[1]) - radius).abs() <= tol);
    ok.then(|| build_fitted_arc(points, center, radius, closed, hidden))
}

fn sample_circle_pair(pts: &[[f64; 2]], closed: bool, last: [f64; 2]) -> ([f64; 2], [f64; 2]) {
    let n = pts.len();
    if closed {
        (pts[n / 3], pts[(2 * n) / 3])
    } else {
        (pts[n / 2], last)
    }
}

fn build_fitted_arc(pts: &[[f64; 2]], c: [f64; 2], r: f64, closed: bool, hidden: bool) -> ViewArc {
    let signed = polyline_signed_sweep(pts, c);
    let ccw = signed >= 0.0;
    let is_full_circle = closed && signed.abs() > PI;
    let sweep_rad = if is_full_circle {
        TAU
    } else {
        signed.abs().min(TAU)
    };
    let sp = if ccw { pts[0] } else { pts[pts.len() - 1] };
    ViewArc {
        center_mm: c,
        radius_mm: r,
        start_angle_rad: (sp[1] - c[1]).atan2(sp[0] - c[0]),
        sweep_rad,
        is_full_circle,
        ccw,
        hidden,
    }
}

fn polyline_signed_sweep(points: &[[f64; 2]], center: [f64; 2]) -> f64 {
    let mut total = 0.0;
    for pair in points.windows(2) {
        let a0 = (pair[0][1] - center[1]).atan2(pair[0][0] - center[0]);
        let a1 = (pair[1][1] - center[1]).atan2(pair[1][0] - center[0]);
        let mut d = a1 - a0;
        while d <= -PI {
            d += TAU;
        }
        while d > PI {
            d -= TAU;
        }
        total += d;
    }
    total
}

fn circumcircle(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<([f64; 2], f64)> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if !d.is_finite() || d.abs() <= NORM_EPS {
        return None;
    }
    let a2 = a[0] * a[0] + a[1] * a[1];
    let b2 = b[0] * b[0] + b[1] * b[1];
    let c2 = c[0] * c[0] + c[1] * c[1];
    let ux = (a2 * (b[1] - c[1]) + b2 * (c[1] - a[1]) + c2 * (a[1] - b[1])) / d;
    let uy = (a2 * (c[0] - b[0]) + b2 * (a[0] - c[0]) + c2 * (b[0] - a[0])) / d;
    let r = (a[0] - ux).hypot(a[1] - uy);
    (ux.is_finite() && uy.is_finite() && r.is_finite() && r > GEOM_EPS).then_some(([ux, uy], r))
}

fn accumulate_weighted(acc: &mut [f64; 3], pt: [f64; 2], weight: f64) {
    if weight > GEOM_EPS {
        acc[0] += pt[0] * weight;
        acc[1] += pt[1] * weight;
        acc[2] += weight;
    }
}

fn accumulate_polyline(acc: &mut [f64; 3], points: &[[f64; 2]]) {
    for pair in points.windows(2) {
        let seg = ViewSegment {
            start: pair[0],
            end: pair[1],
            hidden: false,
        };
        accumulate_weighted(acc, seg.midpoint(), seg.length());
    }
}

fn vertex_bounds_center(geom: &ViewGeometry) -> Option<[f64; 2]> {
    let pts = geom
        .segments
        .iter()
        .flat_map(|s| [s.start, s.end])
        .chain(geom.arcs.iter().map(|a| a.center_mm))
        .chain(geom.polylines.iter().flat_map(|l| l.points.iter().copied()));
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in pts {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    (lo[0].is_finite() && hi[0].is_finite())
        .then_some([(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5])
}
