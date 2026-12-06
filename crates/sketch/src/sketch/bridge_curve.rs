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
    if !length.is_finite() || length <= 1.0e-9 {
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
    if span_len <= 1.0e-9 || chord_len <= 1.0e-9 {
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
    if dist_sq(neighbor, adjusted) <= 1.0e-12 {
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
    if !len.is_finite() || len <= 1.0e-9 {
        return Err(SketchError::Definition(format!(
            "bridge curve tangent on {entity:?}: expected a nonzero finite direction"
        )));
    }
    Ok([v[0] / len, v[1] / len])
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::SPLINE_FIT_CHORD;

    #[test]
    fn collinear_lines_plan_straight_bridge_of_exact_gap_length() {
        let mut sketch = Sketch2D::default();
        let [p1, p2, p3, p4, l1, l2] = [1, 2, 3, 4, 5, 6].map(SketchEntityId);
        sketch.add_point(p1, [-8.2655, 0.0]).unwrap();
        sketch.add_point(p2, [-6.3058, 0.0]).unwrap();
        sketch.add_point(p3, [0.0, 0.0]).unwrap();
        sketch.add_point(p4, [2.0, 0.0]).unwrap();
        sketch.add_line(l1, [p1, p2]).unwrap();
        sketch.add_line(l2, [p3, p4]).unwrap();

        let e1 = pick_bridge_curve_end(&sketch, l1, [-6.4, 0.0]).unwrap();
        let e2 = pick_bridge_curve_end(&sketch, l2, [0.1, 0.0]).unwrap();
        assert_eq!(e1.endpoint, p2);
        assert_eq!(e2.endpoint, p3);
        let plan = plan_bridge_curve(&sketch, e1, e2).unwrap();
        assert!(plan.fit_adjustments.is_empty());
        for pt in plan.control_points {
            assert!(pt[1].abs() < 1e-12);
        }
        assert!((plan.control_points[3][0] - plan.control_points[0][0] - 6.3058).abs() < 1e-12);
    }

    #[test]
    fn separated_arcs_pick_requested_side_and_produce_curved_bridge() {
        let mut sketch = Sketch2D::default();
        let [c1, a1, b1, arc1] = [1, 2, 3, 4].map(SketchEntityId);
        let [c2, a2, b2, arc2] = [5, 6, 7, 8].map(SketchEntityId);
        sketch.add_point(c1, [-2.0, -2.0]).unwrap();
        sketch.add_point(a1, [-3.0, -2.0]).unwrap();
        sketch.add_point(b1, [-1.0, -2.0]).unwrap();
        sketch.add_arc(arc1, c1, [a1, b1], false).unwrap();
        sketch.add_point(c2, [2.0, 2.0]).unwrap();
        sketch.add_point(a2, [1.0, 2.0]).unwrap();
        sketch.add_point(b2, [3.0, 2.0]).unwrap();
        sketch.add_arc(arc2, c2, [a2, b2], false).unwrap();

        let e1 = pick_bridge_curve_end(&sketch, arc1, [-2.9, -1.9]).unwrap();
        let e2 = pick_bridge_curve_end(&sketch, arc2, [1.1, 2.1]).unwrap();
        assert_eq!(e1.endpoint, a1);
        assert_eq!(e2.endpoint, a2);
        assert!((e1.outward_tangent[1] + 1.0).abs() < 1e-9);
        assert!((e2.outward_tangent[1] + 1.0).abs() < 1e-9);
        let plan = plan_bridge_curve(&sketch, e1, e2).unwrap();
        assert!(plan.control_points[1][1] < plan.control_points[0][1]);
    }

    #[test]
    fn fit_spline_bridge_relaxes_unconstrained_fit_spline() {
        let mut sketch = Sketch2D::default();
        let fit_pts = [1, 2, 3, 4].map(SketchEntityId);
        for (id, pos) in
            fit_pts
                .into_iter()
                .zip([[-4.0, 0.0], [-3.5, 1.0], [-2.5, 0.5], [-2.0, 1.0]])
        {
            sketch.add_point(id, pos).unwrap();
        }
        let fit = SketchEntityId(10);
        sketch
            .add_spline(
                SketchSpline2D::new(
                    fit,
                    fit_pts.to_vec(),
                    false,
                    SketchSplineKind::Fit {
                        method: SPLINE_FIT_CHORD,
                    },
                )
                .unwrap(),
            )
            .unwrap();
        let ctrl_pts = [5, 6, 7, 8].map(SketchEntityId);
        for (id, pos) in ctrl_pts
            .into_iter()
            .zip([[1.0, 1.0], [1.8, 0.2], [2.5, 1.5], [3.5, 1.0]])
        {
            sketch.add_point(id, pos).unwrap();
        }
        let ctrl = SketchEntityId(11);
        sketch
            .add_spline(
                SketchSpline2D::new(ctrl, ctrl_pts.to_vec(), false, SketchSplineKind::Control)
                    .unwrap(),
            )
            .unwrap();

        let e1 = pick_bridge_curve_end(&sketch, fit, [-2.1, 0.9]).unwrap();
        let e2 = pick_bridge_curve_end(&sketch, ctrl, [1.1, 0.9]).unwrap();
        let plan = plan_bridge_curve(&sketch, e1, e2).unwrap();
        assert_eq!(plan.fit_adjustments.len(), 1);
        assert_eq!(plan.fit_adjustments[0].0, fit_pts[2]);
    }
}
