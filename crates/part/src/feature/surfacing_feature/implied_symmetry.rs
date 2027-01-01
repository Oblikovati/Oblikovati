// SPDX-License-Identifier: GPL-2.0-only
//! Implied continuity of a free boundary that lies on the symmetry plane (#4405).
//!
//! The mirror image of the surface must continue it across the plane. This is so when each cross
//! derivative at the boundary is along the normal of the plane. The curvature then also continues:
//! the second derivative has the same part in the plane on the two sides, and the surface normal is
//! in the plane. Thus one condition gives the implied tangent and the implied curvature.
use super::{
    SquareBoundaryConstraint, SquareBoundaryCurveSegment, SquareBoundaryOptions,
    SurfacingOperation, resolve_boundary::trim_normalized_curve,
};
use crate::{
    surfacing::{
        ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D,
        primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
    },
    tolerances::CONFUSION_TOL,
    vec3,
};

/// The normal of the usual symmetry plane, the XZ plane through the origin.
const SYMMETRY_NORMAL: [f64; 3] = [0.0, 1.0, 0.0];
const STATIONS: usize = 33;
const CM_PER_MM: f64 = 0.1;

/// Give each free boundary with an implied continuity its condition for this evaluation. The
/// document keeps only the choice, because the condition follows from the curves.
///
/// # Example
/// ```ignore
/// add_implied_sides(&operation, &mut options)?;
/// ```
pub(super) fn add_implied_sides(
    operation: &SurfacingOperation,
    options: &mut SquareBoundaryOptions,
) -> Result<(), String> {
    let SurfacingOperation::Square { c0, c1, d0, d1, .. } = operation else {
        return Ok(());
    };
    let sides = [c0, c1, d0, d1];
    let implied = options.side_curve_refs.iter();
    let implied = implied.filter(|segment| segment.implied.is_some());
    let made = implied.map(|segment| implied_side(sides, segment));
    let made = made.collect::<Result<Vec<_>, _>>()?;
    options.constraints.extend(made);
    Ok(())
}

fn implied_side(
    sides: [&NurbsCurve3D; 4],
    segment: &SquareBoundaryCurveSegment,
) -> Result<SquareBoundaryConstraint, String> {
    let curve = boundary_of(sides, segment)?;
    require_on_plane(&curve)?;
    Ok(SquareBoundaryConstraint {
        slave_edge: segment.slave_edge,
        master_surface: ribbon(&curve, largest_height(&sides)?)?,
        master_edge: SurfaceBoundaryEdge::VMin,
        continuity: ContinuityOrder::ImpliedTangent,
        tangent_scale: segment.implied_scale,
        param_range: segment.param_range,
        master_param_range: None,
        master_ref: None,
    })
}

/// The part of the side that the boundary has.
fn boundary_of(
    sides: [&NurbsCurve3D; 4],
    segment: &SquareBoundaryCurveSegment,
) -> Result<NurbsCurve3D, String> {
    let side = match segment.slave_edge {
        SurfaceBoundaryEdge::VMin => sides[0],
        SurfaceBoundaryEdge::VMax => sides[1],
        SurfaceBoundaryEdge::UMin => sides[2],
        SurfaceBoundaryEdge::UMax => sides[3],
    };
    let curve = side.normalized_domain();
    match segment.param_range {
        Some([from, to]) => trim_normalized_curve(&curve, from, to),
        None => Ok(curve),
    }
}

fn heights(curve: &NurbsCurve3D) -> impl Iterator<Item = f64> + '_ {
    let (from, to) = curve.domain();
    let at = move |step: usize| from + (to - from) * step as f64 / (STATIONS - 1) as f64;
    (0..STATIONS).map(move |step| vec3::dot(curve.eval(at(step)), SYMMETRY_NORMAL))
}

fn largest(heights: impl Iterator<Item = f64>) -> f64 {
    heights.fold(0.0, |most: f64, height| match height.abs() > most.abs() {
        true => height,
        false => most,
    })
}

fn require_on_plane(curve: &NurbsCurve3D) -> Result<(), String> {
    let gap = largest(heights(curve)) / CM_PER_MM;
    match ClassAContinuityTolerances::default().passes_g0(gap) {
        true => Ok(()),
        false => Err(format!(
            "implied continuity at a boundary {:.3} mm from the symmetry plane: expected a \
             boundary on the XZ plane",
            gap.abs()
        )),
    }
}

/// The signed distance of the patch from the plane. A patch in the plane has no mirror image.
fn largest_height(sides: &[&NurbsCurve3D; 4]) -> Result<f64, String> {
    let height = largest(sides.iter().flat_map(|side| heights(side)));
    match height.abs() > CONFUSION_TOL {
        true => Ok(height),
        false => Err(
            "implied continuity of a patch in the symmetry plane: expected boundaries \
             on one side of the XZ plane"
                .into(),
        ),
    }
}

/// The strip that the curve makes along the normal, on the side that has the mirror image.
fn ribbon(curve: &NurbsCurve3D, height: f64) -> Result<NurbsSurfacePatch, String> {
    let step = vec3::scale(SYMMETRY_NORMAL, -height);
    let points = curve.control_points.iter();
    let grid = points.map(|&at| vec![at, vec3::add(at, step)]).collect();
    let weights = curve.weights.as_ref();
    let weights = weights.map(|all| all.iter().map(|&weight| vec![weight; 2]).collect());
    let across = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(curve.degree, 1, curve.knots.clone(), across, grid, weights)
        .map_err(|cause| cause.to_string())
}
