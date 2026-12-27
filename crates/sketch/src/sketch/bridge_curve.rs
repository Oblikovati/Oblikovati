// SPDX-License-Identifier: GPL-2.0-only
//! Pure 2D bridge-curve endpoint selection, outward tangent evaluation, and cubic Bézier planning.
use super::{
    PlanarConstraint, Sketch2D, SketchArc2D, SketchEntityId, SketchError, SketchSpline2D,
    SketchSplineKind,
};

/// One selected open-curve endpoint and its unit outward tangent in sketch coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchBridgeCurveEnd {
    pub curve: SketchEntityId,
    pub endpoint: SketchEntityId,
    pub position: [f64; 2],
    pub outward_tangent: [f64; 2],
}

/// Planned cubic Bézier control points and optional unconstrained fit-spline relaxations.
#[derive(Clone, Debug, PartialEq)]
pub struct BridgeCurvePlan {
    pub control_points: [[f64; 2]; 4],
    pub fit_adjustments: Vec<(SketchEntityId, [f64; 2])>,
}

/// Resolve the endpoint of `curve` closest to `pick` along with its unit outward tangent.
/// Example: `pick_bridge_curve_end(&sketch, arc_id, [-3.0, -2.0])?`.
pub fn pick_bridge_curve_end(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    if let Ok(line) = sketch.line(curve) {
        return pick_line_end(sketch, curve, line.endpoints, pick);
    }
    if let Ok(arc) = sketch.arc(curve) {
        return pick_arc_end(sketch, *arc, pick);
    }
    if let Ok(spline) = sketch.spline(curve) {
        return pick_spline_end(sketch, spline, pick);
    }
    Err(SketchError::Definition(format!(
        "bridge curve source {curve:?}: expected an open line, arc, or spline"
    )))
}

/// Plan a smooth cubic Bézier bridge between two distinct curve endpoints.
/// Example: `plan_bridge_curve(&sketch, first, second)?`.
pub fn plan_bridge_curve(
    sketch: &Sketch2D,
    first: SketchBridgeCurveEnd,
    second: SketchBridgeCurveEnd,
) -> Result<BridgeCurvePlan, SketchError> {
    if first.curve == second.curve {
        return Err(SketchError::Definition(format!(
            "bridge curve source {:?}: expected two distinct open curves",
            first.curve
        )));
    }
    let (chord, length) = bridge_chord(first.position, second.position)?;
    let control_points = bridge_bezier_controls(first, second, length / 3.0);
    let fit_adjustments = collect_fit_adjustments(sketch, first, second, chord);
    Ok(BridgeCurvePlan {
        control_points,
        fit_adjustments,
    })
}

fn bridge_chord(a: [f64; 2], b: [f64; 2]) -> Result<([f64; 2], f64), SketchError> {
    let chord = [b[0] - a[0], b[1] - a[1]];
    let length = chord[0].hypot(chord[1]);
    if !length.is_finite() || length <= crate::tolerances::DIRECTION_TOL {
        return Err(SketchError::Definition(format!(
            "bridge curve chord {length}: expected distinct non-coincident endpoints"
        )));
    }
    Ok((chord, length))
}

fn bridge_bezier_controls(
    first: SketchBridgeCurveEnd,
    second: SketchBridgeCurveEnd,
    handle: f64,
) -> [[f64; 2]; 4] {
    let (p0, p3) = (first.position, second.position);
    let p1 = [
        p0[0] + first.outward_tangent[0] * handle,
        p0[1] + first.outward_tangent[1] * handle,
    ];
    let p2 = [
        p3[0] + second.outward_tangent[0] * handle,
        p3[1] + second.outward_tangent[1] * handle,
    ];
    [p0, p1, p2, p3]
}

fn collect_fit_adjustments(
    sketch: &Sketch2D,
    first: SketchBridgeCurveEnd,
    second: SketchBridgeCurveEnd,
    chord: [f64; 2],
) -> Vec<(SketchEntityId, [f64; 2])> {
    let mut out = Vec::new();
    if let Some(adj) = unconstrained_fit_relaxation(sketch, first, chord) {
        out.push(adj);
    }
    if let Some(adj) = unconstrained_fit_relaxation(sketch, second, [-chord[0], -chord[1]]) {
        out.push(adj);
    }
    out
}

fn pick_line_end(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    endpoints: [SketchEntityId; 2],
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let (a, b) = (
        sketch.point(endpoints[0])?.position,
        sketch.point(endpoints[1])?.position,
    );
    let (ep, pos, other) = nearest_endpoint(pick, (endpoints[0], a), (endpoints[1], b));
    let dir = [pos[0] - other[0], pos[1] - other[1]];
    bridge_end(curve, ep, pos, dir)
}

fn pick_arc_end(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let center = sketch.point(arc.center)?.position;
    let (a, b) = (
        sketch.point(arc.start)?.position,
        sketch.point(arc.end)?.position,
    );
    let pick_start = dist_sq(pick, a) <= dist_sq(pick, b);
    let (ep, pos) = if pick_start {
        (arc.start, a)
    } else {
        (arc.end, b)
    };
    let outward = arc_outward_dir(center, pos, arc.counter_clockwise, pick_start);
    bridge_end(arc.id, ep, pos, outward)
}

fn nearest_endpoint(
    pick: [f64; 2],
    first: (SketchEntityId, [f64; 2]),
    second: (SketchEntityId, [f64; 2]),
) -> (SketchEntityId, [f64; 2], [f64; 2]) {
    if dist_sq(pick, first.1) <= dist_sq(pick, second.1) {
        (first.0, first.1, second.1)
    } else {
        (second.0, second.1, first.1)
    }
}

fn bridge_end(
    curve: SketchEntityId,
    endpoint: SketchEntityId,
    position: [f64; 2],
    raw_dir: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let outward_tangent = unit_vector(raw_dir, curve)?;
    Ok(SketchBridgeCurveEnd {
        curve,
        endpoint,
        position,
        outward_tangent,
    })
}

fn arc_outward_dir(center: [f64; 2], pos: [f64; 2], ccw: bool, pick_start: bool) -> [f64; 2] {
    let r = [pos[0] - center[0], pos[1] - center[1]];
    let along = if ccw { [-r[1], r[0]] } else { [r[1], -r[0]] };
    if pick_start {
        [-along[0], -along[1]]
    } else {
        along
    }
}

fn pick_spline_end(
    sketch: &Sketch2D,
    spline: &SketchSpline2D,
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let [first, second, prev_last, last] = open_spline_end_ids(spline)?;
    let (p_first, p_last) = (sketch.point(first)?.position, sketch.point(last)?.position);
    let (ep, pos, neighbor_id) = if dist_sq(pick, p_first) <= dist_sq(pick, p_last) {
        (first, p_first, second)
    } else {
        (last, p_last, prev_last)
    };
    let n = sketch.point(neighbor_id)?.position;
    bridge_end(spline.id(), ep, pos, [pos[0] - n[0], pos[1] - n[1]])
}

fn open_spline_end_ids(spline: &SketchSpline2D) -> Result<[SketchEntityId; 4], SketchError> {
    if spline.closed() {
        return Err(SketchError::Definition(format!(
            "bridge curve spline {:?}: expected an open spline",
            spline.id()
        )));
    }
    let pts = spline.points();
    if pts.len() < 2 {
        return Err(SketchError::Definition(format!(
            "bridge curve spline {:?}: expected at least two points",
            spline.id()
        )));
    }
    Ok([pts[0], pts[1], pts[pts.len() - 2], pts[pts.len() - 1]])
}

fn unconstrained_fit_relaxation(
    sketch: &Sketch2D,
    end: SketchBridgeCurveEnd,
    chord: [f64; 2],
) -> Option<(SketchEntityId, [f64; 2])> {
    let neighbor_id = free_fit_neighbor(sketch, end)?;
    let neighbor = sketch.point(neighbor_id).ok()?.position;
    let adjusted = relaxed_neighbor_pos(end.position, neighbor, chord)?;
    (dist_sq(neighbor, adjusted) > crate::tolerances::PARAMETRIC_TOL)
        .then_some((neighbor_id, adjusted))
}

fn relaxed_neighbor_pos(
    end_pos: [f64; 2],
    neighbor: [f64; 2],
    chord: [f64; 2],
) -> Option<[f64; 2]> {
    let span_len = (end_pos[0] - neighbor[0]).hypot(end_pos[1] - neighbor[1]);
    let chord_len = chord[0].hypot(chord[1]);
    if span_len <= crate::tolerances::DIRECTION_TOL || chord_len <= crate::tolerances::DIRECTION_TOL
    {
        return None;
    }
    let tx = end_pos[0] - (chord[0] / chord_len) * span_len;
    let ty = end_pos[1] - (chord[1] / chord_len) * span_len;
    Some([
        neighbor[0] + (tx - neighbor[0]) * 0.25,
        neighbor[1] + (ty - neighbor[1]) * 0.25,
    ])
}

fn free_fit_neighbor(sketch: &Sketch2D, end: SketchBridgeCurveEnd) -> Option<SketchEntityId> {
    let spline = sketch.spline(end.curve).ok()?;
    if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) || spline.closed() {
        return None;
    }
    let pts = spline.points();
    if pts.len() < 3 {
        return None;
    }
    let neighbor = if pts[0] == end.endpoint {
        pts[1]
    } else if pts[pts.len() - 1] == end.endpoint {
        pts[pts.len() - 2]
    } else {
        return None;
    };
    (!is_point_locked(sketch, neighbor)).then_some(neighbor)
}

fn is_point_locked(sketch: &Sketch2D, point: SketchEntityId) -> bool {
    sketch.constraints().iter().any(|c| match &c.relation {
        PlanarConstraint::Fix { point: id, .. } => *id == point,
        PlanarConstraint::Ground { points } => points.iter().any(|p| p.id == point),
        _ => false,
    })
}

fn dist_sq(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}

fn unit_vector(v: [f64; 2], entity: SketchEntityId) -> Result<[f64; 2], SketchError> {
    let len = v[0].hypot(v[1]);
    if !len.is_finite() || len <= crate::tolerances::DIRECTION_TOL {
        return Err(SketchError::Definition(format!(
            "bridge curve tangent on {entity:?}: expected a nonzero finite direction"
        )));
    }
    Ok([v[0] / len, v[1] / len])
}

#[cfg(test)]
#[path = "bridge_curve_tests.rs"]
mod tests;
