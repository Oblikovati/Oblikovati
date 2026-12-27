// SPDX-License-Identifier: GPL-2.0-only
//! Placement and equation-curve parsing helpers for [`super::wire_shapes`] (#3908).

use super::{
    SketchEntityId, SketchEquationCoordinateSystem, SketchEquationCurve2D,
    SketchEquationCurveEvaluation, SketchEquationCurveInput, SketchEquationRepresentation,
    SketchError, SketchRectangleSeed, SketchSlotPlacement, wire_shapes::EquationCurveInsertSpec,
};
use crate::kernel::planar_curve::{CircumcircleOptions, construct_planar_circumcircle};

pub(super) fn prepend_id(first: SketchEntityId, rest: Vec<SketchEntityId>) -> Vec<SketchEntityId> {
    let mut out = Vec::with_capacity(1 + rest.len());
    out.push(first);
    out.extend(rest);
    out
}

pub(super) fn validate_equation_eval(
    spec: EquationCurveInsertSpec<'_>,
    eval: &SketchEquationCurveEvaluation,
) -> Result<(), SketchError> {
    if eval.can_accept && eval.samples.len() >= 2 {
        return Ok(());
    }
    let reason = eval
        .unit_warning()
        .unwrap_or("valid finite equation expressions and t0 < t1 bounds");
    Err(SketchError::Definition(format!(
        "equation curve ({:?}, {:?}) [{}, {}]: expected {reason}",
        spec.x_expr, spec.y_expr, spec.t0, spec.t1
    )))
}

pub(super) fn build_equation_curve(
    id: SketchEntityId,
    ordinal: u64,
    input: SketchEquationCurveInput,
    endpoints: Option<[SketchEntityId; 2]>,
    samples: Vec<[f64; 2]>,
) -> SketchEquationCurve2D {
    let SketchEquationCurveInput {
        representation,
        coordinate_system,
        expr_a,
        expr_b,
        min_expr,
        max_expr,
        ..
    } = input;
    SketchEquationCurve2D {
        id,
        ordinal,
        representation,
        coordinate_system,
        expr_a,
        expr_b,
        min_expr,
        max_expr,
        offset: [0.0, 0.0],
        rotation_deg: 0.0,
        endpoints,
        samples,
    }
}

pub(super) fn resolve_slot_placement(
    variant: &str,
    points: &[[f64; 2]],
    ccw: bool,
    sweep_rad: f64,
) -> Result<SketchSlotPlacement, SketchError> {
    match variant {
        "" | "centerToCenter" | "centers" => Ok(SketchSlotPlacement::Centers(exact_pts(points)?)),
        "overall" => Ok(SketchSlotPlacement::Overall(exact_pts(points)?)),
        "slotCenter" | "centerPoint" => Ok(SketchSlotPlacement::SlotCenter(exact_pts(points)?)),
        "arc" => arc_slot_placement(points, ccw),
        "arcThreePoint" | "threePointArc" => three_point_arc_slot_placement(points),
        "arcCenterPoint" | "centerPointArc" => center_point_arc_placement(points, sweep_rad),
        other => Err(SketchError::Definition(format!(
            "slot variant {other:?}: expected centerToCenter, overall, slotCenter, arc, arcThreePoint, or arcCenterPoint"
        ))),
    }
}

fn center_point_arc_placement(
    points: &[[f64; 2]],
    sweep: f64,
) -> Result<SketchSlotPlacement, SketchError> {
    let [center, start] = exact_pts(points)?;
    Ok(SketchSlotPlacement::ArcCenterPoint {
        center,
        start,
        sweep,
    })
}

fn arc_slot_placement(points: &[[f64; 2]], ccw: bool) -> Result<SketchSlotPlacement, SketchError> {
    let [center, start, end] = exact_pts(points)?;
    Ok(SketchSlotPlacement::Arc {
        center,
        endpoints: [start, end],
        counter_clockwise: ccw,
    })
}

fn three_point_arc_slot_placement(points: &[[f64; 2]]) -> Result<SketchSlotPlacement, SketchError> {
    let [start, end, mid] = exact_pts(points)?;
    let opts = CircumcircleOptions {
        maximum_point_residual: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
    };
    let circ = construct_planar_circumcircle([start, mid, end], opts)
        .map_err(|e| SketchError::Definition(format!("arcThreePoint slot: {e}")))?;
    Ok(SketchSlotPlacement::Arc {
        center: circ.center,
        endpoints: [start, end],
        counter_clockwise: arc_ccw_through(circ.center, start, mid, end),
    })
}

fn arc_ccw_through(c: [f64; 2], s: [f64; 2], m: [f64; 2], e: [f64; 2]) -> bool {
    let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let norm = |a: f64| a.rem_euclid(tau);
    norm(ang(m) - ang(s)) < norm(ang(e) - ang(s))
}

fn exact_pts<const N: usize>(points: &[[f64; 2]]) -> Result<[[f64; 2]; N], SketchError> {
    points.try_into().map_err(|_| {
        SketchError::Definition(format!(
            "slot points len {}: expected exactly {N} defining points",
            points.len()
        ))
    })
}

pub(super) fn rectangle_seed(
    variant: &str,
    points: &[[f64; 2]],
) -> Result<SketchRectangleSeed, SketchError> {
    match (variant, points) {
        ("threePoint", [a, b, c]) => Ok(SketchRectangleSeed::ThreePoints([*a, *b, *c])),
        ("center", [center, corner]) => Ok(SketchRectangleSeed::Center([*center, *corner])),
        (name, [a, b]) if name != "threePoint" => Ok(SketchRectangleSeed::Corners([*a, *b])),
        _ => Err(SketchError::Definition(format!(
            "rectangle variant {variant:?} with {} points: expected 2 points (or 3 for threePoint)",
            points.len()
        ))),
    }
}

pub(super) fn build_equation_input(
    spec: EquationCurveInsertSpec<'_>,
) -> Result<SketchEquationCurveInput, SketchError> {
    validate_equation_bounds(spec.t0, spec.t1)?;
    let (representation, coordinate_system) = parse_equation_variant(spec.variant)?;
    let expr_b = (representation == SketchEquationRepresentation::Parametric)
        .then(|| spec.y_expr.to_owned());
    Ok(SketchEquationCurveInput {
        representation,
        coordinate_system,
        expr_a: spec.x_expr.to_owned(),
        expr_b,
        min_expr: format!("{}", spec.t0),
        max_expr: format!("{}", spec.t1),
        offset: [0.0, 0.0],
        rotation_deg: 0.0,
    })
}

fn validate_equation_bounds(t0: f64, t1: f64) -> Result<(), SketchError> {
    if !t0.is_finite() || !t1.is_finite() || t0 >= t1 {
        return Err(SketchError::Definition(format!(
            "equation curve bounds [{t0}, {t1}]: expected finite t0 < t1"
        )));
    }
    Ok(())
}

fn parse_equation_variant(
    variant: &str,
) -> Result<(SketchEquationRepresentation, SketchEquationCoordinateSystem), SketchError> {
    use SketchEquationCoordinateSystem as C;
    use SketchEquationRepresentation as R;
    match variant {
        "" | "parametric" | "parametricCartesian" => Ok((R::Parametric, C::Cartesian)),
        "polar" | "parametricPolar" => Ok((R::Parametric, C::Polar)),
        "explicit" | "explicitCartesian" => Ok((R::Explicit, C::Cartesian)),
        "explicitPolar" => Ok((R::Explicit, C::Polar)),
        other => Err(SketchError::Definition(format!(
            "equationCurve variant {other:?}: expected parametric, polar, explicit, or explicitPolar"
        ))),
    }
}
