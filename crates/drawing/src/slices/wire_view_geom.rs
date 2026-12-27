// SPDX-License-Identifier: GPL-2.0-only
//! Extracted 2D sheet-space view geometry (segments, arcs/circles, polylines) for wire handlers.

use crate::{
    codec::SavedDrawingLine,
    model::{DrawingBaseViewDefinition, DrawingViewSketchEntity},
    models::DrawingModels,
    presentation::circle_line,
    projection::{ProjectedDrawingView, SheetCurve},
    tolerances::{GEOM_EPS, NORM_EPS},
};
use oblikovati_foundation::{DomainError, PlanarArc, PlanarCurve};
use std::f64::consts::TAU;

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
        let nearest = self.nearest_point(pt);
        (pt[0] - nearest[0]).hypot(pt[1] - nearest[1])
    }

    pub(super) fn nearest_point(self, pt: [f64; 2]) -> [f64; 2] {
        let ab = [self.end[0] - self.start[0], self.end[1] - self.start[1]];
        let ap = [pt[0] - self.start[0], pt[1] - self.start[1]];
        let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
        if len_sq <= NORM_EPS {
            return self.start;
        }
        let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / len_sq).clamp(0.0, 1.0);
        [self.start[0] + t * ab[0], self.start[1] + t * ab[1]]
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

    pub(super) fn middle_mm(self) -> [f64; 2] {
        let angle = self.start_angle_rad + 0.5 * self.sweep_rad;
        let [x, y] = self.center_mm;
        [
            x + self.radius_mm * angle.cos(),
            y + self.radius_mm * angle.sin(),
        ]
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
    /// Hatching and outlines: a dimension or a note must not read them as model curves.
    pub symbols: Vec<PlanarCurve>,
    /// The curves of each overlay of the view, in the order of the overlays.
    pub overlays: Vec<Vec<SheetCurve>>,
}

/// Extract all 2D curves (projected part HLR, draft box, and view sketches) in sheet mm.
pub(super) fn extract_view_geometry(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    models: &DrawingModels<'_>,
) -> Result<ViewGeometry, DomainError> {
    Ok(view_geometry(view, models.project(views, view)?.as_ref()))
}

/// The curves of a view that is already projected; a draft view has only its box and sketches.
pub(super) fn view_geometry(
    view: &DrawingBaseViewDefinition,
    projected: Option<&ProjectedDrawingView>,
) -> ViewGeometry {
    let mut geom = ViewGeometry::default();
    if let Some([w, h]) = view.draft_size_mm {
        push_rect_segments(&mut geom.segments, view.center_x_mm, view.center_y_mm, w, h);
    } else if let Some(projected) = projected {
        geom.symbols.clone_from(&projected.symbols);
        geom.overlays.clone_from(&projected.overlays);
        for placed in united_curves(projected.curves.clone()) {
            append_curve(placed, &mut geom);
        }
    }
    append_view_sketches(view, &mut geom);
    geom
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

/// The lines of a sketch of a view on the sheet.
pub(super) fn sketch_lines(view: &DrawingBaseViewDefinition, name: &str) -> Vec<Vec<[f64; 2]>> {
    let origin = [view.center_x_mm, view.center_y_mm];
    let mut shown = ViewGeometry::default();
    let sketch = view.sketches.iter().find(|sketch| sketch.name == name);
    for entity in sketch.iter().flat_map(|sketch| &sketch.entities) {
        append_sketch_entity(origin, entity, &mut shown);
    }
    let segments = shown.segments.iter().map(|it| vec![it.start, it.end]);
    let circles = shown.arcs.iter();
    let circles = circles.map(|it| circle_line(it.center_mm, it.radius_mm));
    segments.chain(circles).collect()
}

fn append_sketch_entity(o: [f64; 2], entity: &DrawingViewSketchEntity, geom: &mut ViewGeometry) {
    use DrawingViewSketchEntity as E;
    match *entity {
        E::Line {
            start_mm: s,
            end_mm: e,
        } => geom.segments.push(offset_segment(o, s, e)),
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

fn offset_segment(o: [f64; 2], s: [f64; 2], e: [f64; 2]) -> ViewSegment {
    ViewSegment {
        start: [o[0] + s[0], o[1] + s[1]],
        end: [o[0] + e[0], o[1] + e[1]],
        hidden: false,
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

/// Put an exact curve in the list of its type. A curve is an arc only when the projection of the
/// model says so, thus an ellipse is never read as a circle (#4397).
pub(super) fn append_curve(placed: SheetCurve, geom: &mut ViewGeometry) {
    let hidden = placed.hidden;
    match placed.curve {
        PlanarCurve::Segment { start, end } => {
            geom.segments.push(ViewSegment { start, end, hidden });
        }
        PlanarCurve::Arc(arc) if arc.is_circular() => geom.arcs.push(view_arc(arc, hidden)),
        curve => geom.polylines.push(SavedDrawingLine {
            points: curve.display_points(crate::DISPLAY_MESH.chord_error),
            hidden,
        }),
    }
}

fn view_arc(arc: PlanarArc, hidden: bool) -> ViewArc {
    ViewArc {
        center_mm: arc.center,
        radius_mm: arc.radii[0],
        // The angles of a view arc always go counterclockwise.
        start_angle_rad: arc.start.min(arc.end()),
        sweep_rad: arc.sweep.abs(),
        is_full_circle: arc.is_closed(),
        ccw: arc.sweep >= 0.0,
        hidden,
    }
}

/// HLR cuts a curve at each seam and lists an edge that is sharp and also an outline two times.
fn united_curves(curves: Vec<SheetCurve>) -> Vec<SheetCurve> {
    let (hidden, visible): (Vec<_>, Vec<_>) = curves.into_iter().partition(|placed| placed.hidden);
    let unite = |placed: Vec<SheetCurve>, hidden: bool| {
        let curves = placed.into_iter().map(|placed| placed.curve).collect();
        let united = PlanarCurve::join(curves, GEOM_EPS);
        united
            .into_iter()
            .map(move |curve| SheetCurve { curve, hidden })
    };
    unite(visible, false).chain(unite(hidden, true)).collect()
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
