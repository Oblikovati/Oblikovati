// SPDX-License-Identifier: GPL-2.0-only
//! The rail surface with its crown and the continuity on each rail (#4405).
use super::{
    SquareBoundaryConstraint, SquareBoundaryOptions, SurfacingOperation,
    eval_helpers::apply_crown_and_mode, eval_ops::unexpected_variant_err,
    eval_square::continuity_rank,
};
use crate::{
    surfacing::{
        NurbsCurve3D, SurfaceBoundaryEdge,
        align_rebuild::{AlignSurfaceOptions, align_surface_edge_with_options},
        primary_surfaces::{
            NurbsSurfacePatch, PrimarySurfaceError,
            rail::{RailOptions, RailShape, RailTransformControl, rail_surface_multi},
        },
    },
    tolerances::CONFUSION_TOL,
    vec3,
};

/// Spans along the rails of a surface with a crown, which moves the rows between the ends.
const CROWN_SPANS: usize = 8;
/// A change of the rows at a side must not reach the third row before an inner knot.
const ROWS_BEFORE_KNOT: usize = 3;

pub(super) fn eval_rail_op(
    op: &SurfacingOperation,
    boundary: Option<&SquareBoundaryOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Rail {
        crown, parallel, ..
    } = op
    else {
        return unexpected_variant_err("rail");
    };
    let sides = boundary.map_or(&[][..], |it| &it.constraints);
    let has_crown = crown.abs() > CONFUSION_TOL;
    let mut patch = moved_surface(op, sides, if has_crown { CROWN_SPANS } else { 0 })?;
    if has_crown || *parallel {
        apply_crown_and_mode(&mut patch, *crown, *parallel);
    }
    sides.iter().try_fold(patch, aligned)
}

/// The surface before its crown and its continuity.
fn moved_surface(
    op: &SurfacingOperation,
    sides: &[SquareBoundaryConstraint],
    fewest_spans: usize,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Rail {
        profile,
        more_profiles,
        rail_1,
        rail_2,
        shape,
        ..
    } = op
    else {
        return unexpected_variant_err("rail");
    };
    let curves = [std::slice::from_ref(profile), more_profiles].concat();
    let options = options_for(shape, sides, &curves, fewest_spans)?;
    rail_surface_multi(&curves, rail_1, rail_2.as_ref(), &options)
}

fn options_for(
    shape: &RailShape,
    sides: &[SquareBoundaryConstraint],
    curves: &[NurbsCurve3D],
    fewest_spans: usize,
) -> Result<RailOptions, PrimarySurfaceError> {
    require_complete_rails(shape, sides)?;
    Ok(RailOptions {
        shape: *shape,
        fewest_degree: degree_for(sides, curves),
        fewest_spans,
    })
}

/// A continuity joins a complete side of the surface to a complete edge of another one.
fn require_complete_rails(
    shape: &RailShape,
    sides: &[SquareBoundaryConstraint],
) -> Result<(), PrimarySurfaceError> {
    let has_part = shape.segments.is_some();
    let leaves_rail = shape.transform_control == RailTransformControl::RotateNoTrim;
    match !sides.is_empty() && (has_part || leaves_rail) {
        true => Err(PrimarySurfaceError::InvalidInput(format!(
            "continuity on a rail with {shape:?}: expected complete rails at the sides of the \
             surface, without Curve Segments and Rotate no trim"
        ))),
        false => Ok(()),
    }
}

/// The degree that gives each rail its own rows, or zero without a continuity.
fn degree_for(sides: &[SquareBoundaryConstraint], curves: &[NurbsCurve3D]) -> usize {
    let ranks = sides.iter().map(|side| continuity_rank(side.continuity));
    let Some(largest) = ranks.clone().max() else {
        return 0;
    };
    let is_one_span = |curve: &NurbsCurve3D| curve.control_points.len() == curve.degree + 1;
    let of_sides = ranks.sum::<usize>() + 1;
    match curves.iter().all(is_one_span) {
        true => of_sides,
        false => of_sides.max(largest + ROWS_BEFORE_KNOT),
    }
}

fn aligned(
    patch: NurbsSurfacePatch,
    side: &SquareBoundaryConstraint,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let options = AlignSurfaceOptions {
        tangent_scale: side.tangent_scale,
        ..AlignSurfaceOptions::default()
    };
    let (fixed, edge) = (&side.master_surface, side.master_edge);
    align_surface_edge_with_options(
        fixed,
        edge,
        &patch,
        side.slave_edge,
        side.continuity,
        options,
    )
    .map_err(PrimarySurfaceError::InvalidInput)
}

/// The side of a rail surface that lies on `rail`. The rails are at the ends of U.
///
/// # Example
/// `let side = rail_side(&operation.build_patch()?, &rail_1);`
pub(crate) fn rail_side(patch: &NurbsSurfacePatch, rail: &NurbsCurve3D) -> SurfaceBoundaryEdge {
    let (start, end) = rail.domain();
    let gap = |u: f64| {
        let place = patch.eval(u, 0.5);
        let steps = (0..=64).map(|step| start + (end - start) * f64::from(step) / 64.0);
        let gaps = steps.map(|at| vec3::dist(rail.eval(at), place));
        gaps.fold(f64::INFINITY, f64::min)
    };
    match gap(0.0) <= gap(1.0) {
        true => SurfaceBoundaryEdge::UMin,
        false => SurfaceBoundaryEdge::UMax,
    }
}
