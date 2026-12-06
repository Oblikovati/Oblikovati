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

/// Return the two authored endpoint IDs of an open sketch curve, or `None` if ineligible.
/// Example: `bridge_curve_endpoints(&sketch, line_id)`.
pub fn bridge_curve_endpoints(
    sketch: &Sketch2D,
    curve: SketchEntityId,
) -> Option<[SketchEntityId; 2]> {
    if let Ok(line) = sketch.line(curve) {
        return Some(line.endpoints);
    }
    if let Ok(arc) = sketch.arc(curve) {
        return Some([arc.start, arc.end]);
    }
    if let Ok(spline) = sketch.spline(curve)
        && !spline.closed()
    {
        let first = *spline.points().first()?;
        let last = *spline.points().last()?;
        return Some([first, last]);
    }
    None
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
    let chord = [
        second.position[0] - first.position[0],
        second.position[1] - first.position[1],
    ];
    let length = chord[0].hypot(chord[1]);
    if !length.is_finite() || length <= crate::tolerances::DIRECTION_TOL {
        return Err(SketchError::Definition(format!(
            "bridge curve chord {length}: expected distinct non-coincident endpoints"
        )));
    }
    let handle = length / 3.0;
    let p0 = first.position;
    let p3 = second.position;
    let p1 = [
        p0[0] + first.outward_tangent[0] * handle,
        p0[1] + first.outward_tangent[1] * handle,
    ];
    let p2 = [
        p3[0] + second.outward_tangent[0] * handle,
        p3[1] + second.outward_tangent[1] * handle,
    ];
    let mut fit_adjustments = Vec::new();
    if let Some(adj) = unconstrained_fit_relaxation(sketch, first, chord) {
        fit_adjustments.push(adj);
    }
    if let Some(adj) = unconstrained_fit_relaxation(sketch, second, [-chord[0], -chord[1]]) {
        fit_adjustments.push(adj);
    }
    Ok(BridgeCurvePlan {
        control_points: [p0, p1, p2, p3],
        fit_adjustments,
    })
}

fn pick_line_end(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    endpoints: [SketchEntityId; 2],
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let a = sketch.point(endpoints[0])?.position;
    let b = sketch.point(endpoints[1])?.position;
    let pick_first = dist_sq(pick, a) <= dist_sq(pick, b);
    let (endpoint, position, other) = if pick_first {
        (endpoints[0], a, b)
    } else {
        (endpoints[1], b, a)
    };
    let outward_tangent = unit_vector([position[0] - other[0], position[1] - other[1]], curve)?;
    Ok(SketchBridgeCurveEnd {
        curve,
        endpoint,
        position,
        outward_tangent,
    })
}

fn pick_arc_end(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let center = sketch.point(arc.center)?.position;
    let a = sketch.point(arc.start)?.position;
    let b = sketch.point(arc.end)?.position;
    let pick_start = dist_sq(pick, a) <= dist_sq(pick, b);
    let (endpoint, position) = if pick_start {
        (arc.start, a)
    } else {
        (arc.end, b)
    };
    let radial = [position[0] - center[0], position[1] - center[1]];
    let along = if arc.counter_clockwise {
        [-radial[1], radial[0]]
    } else {
        [radial[1], -radial[0]]
    };
    let outward = if pick_start {
        [-along[0], -along[1]]
    } else {
        along
    };
    let outward_tangent = unit_vector(outward, arc.id)?;
    Ok(SketchBridgeCurveEnd {
        curve: arc.id,
        endpoint,
        position,
        outward_tangent,
    })
}

fn pick_spline_end(
    sketch: &Sketch2D,
    spline: &SketchSpline2D,
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    if spline.closed() {
        return Err(SketchError::Definition(format!(
            "bridge curve spline {:?}: expected an open spline",
            spline.id()
        )));
    }
    let pts = spline.points();
    let (first_id, second_id, prev_last_id, last_id) = match pts {
        [first, second, ..] if pts.len() >= 2 => {
            (*first, *second, pts[pts.len() - 2], pts[pts.len() - 1])
        }
        _ => {
            return Err(SketchError::Definition(format!(
                "bridge curve spline {:?}: expected at least two points",
                spline.id()
            )));
        }
    };
    let p_first = sketch.point(first_id)?.position;
    let p_last = sketch.point(last_id)?.position;
    let pick_first = dist_sq(pick, p_first) <= dist_sq(pick, p_last);
    let (endpoint, position, neighbor_id) = if pick_first {
        (first_id, p_first, second_id)
    } else {
        (last_id, p_last, prev_last_id)
    };
    let neighbor = sketch.point(neighbor_id)?.position;
    let outward_tangent = unit_vector(
        [position[0] - neighbor[0], position[1] - neighbor[1]],
        spline.id(),
    )?;
    Ok(SketchBridgeCurveEnd {
        curve: spline.id(),
        endpoint,
        position,
        outward_tangent,
    })
}

fn unconstrained_fit_relaxation(
    sketch: &Sketch2D,
    end: SketchBridgeCurveEnd,
    chord: [f64; 2],
) -> Option<(SketchEntityId, [f64; 2])> {
    let spline = sketch.spline(end.curve).ok()?;
    if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) || spline.closed() {
        return None;
    }
    let pts = spline.points();
    if pts.len() < 3 {
        return None;
    }
    let neighbor_id = if pts[0] == end.endpoint {
        pts[1]
    } else if pts[pts.len() - 1] == end.endpoint {
        pts[pts.len() - 2]
    } else {
        return None;
    };
    if is_point_locked(sketch, neighbor_id) {
        return None;
    }
    let neighbor = sketch.point(neighbor_id).ok()?.position;
    let span = [end.position[0] - neighbor[0], end.position[1] - neighbor[1]];
    let span_len = span[0].hypot(span[1]);
    let chord_len = chord[0].hypot(chord[1]);
    if span_len <= crate::tolerances::DIRECTION_TOL || chord_len <= crate::tolerances::DIRECTION_TOL
    {
        return None;
    }
    let chord_dir = [chord[0] / chord_len, chord[1] / chord_len];
    let target = [
        end.position[0] - chord_dir[0] * span_len,
        end.position[1] - chord_dir[1] * span_len,
    ];
    let blend = 0.25;
    let adjusted = [
        neighbor[0] + (target[0] - neighbor[0]) * blend,
        neighbor[1] + (target[1] - neighbor[1]) * blend,
    ];
    if dist_sq(neighbor, adjusted) <= crate::tolerances::PARAMETRIC_TOL {
        return None;
    }
    Some((neighbor_id, adjusted))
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
