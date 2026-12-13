// SPDX-License-Identifier: GPL-2.0-only
//! Primitive surface and B-Rep body evaluation helpers for `SurfacingOperation`.

use super::SurfacingOperation;
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::advanced_ops::set_planar;
use crate::surfacing::fillets_blends::build_surface_fillet_with_trim;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_cone_with_options,
    primitive_cube_with_options, primitive_cylinder_with_options, primitive_plane_with_options,
    primitive_sphere_with_options, primitive_torus_with_options,
};

pub(super) fn eval_primitive_patch(
    op: &SurfacingOperation,
) -> Option<Result<NurbsSurfacePatch, PrimarySurfaceError>> {
    match op {
        SurfacingOperation::PrimitivePlane { .. } => Some(eval_plane_patch(op)),
        SurfacingOperation::PrimitiveCylinder { .. } => Some(eval_cylinder_patch(op)),
        SurfacingOperation::PrimitiveSphere { .. } => Some(eval_sphere_patch(op)),
        SurfacingOperation::PrimitiveCone { .. } => Some(eval_cone_patch(op)),
        SurfacingOperation::PrimitiveTorus { .. } => Some(eval_torus_patch(op)),
        SurfacingOperation::PrimitiveCube { .. } => {
            Some(body_only_err("PrimitiveCube produces a 6-face B-Rep body"))
        }
        _ => None,
    }
}

pub(super) fn eval_primitive_body(
    op: &SurfacingOperation,
) -> Option<Result<BrepBodyModel, String>> {
    match op {
        SurfacingOperation::PrimitiveCylinder { .. } => Some(eval_cylinder_body(op)),
        SurfacingOperation::PrimitiveCone { .. } => Some(eval_cone_body(op)),
        SurfacingOperation::PrimitiveCube { .. } => Some(eval_cube_body(op)),
        SurfacingOperation::SetPlanar {
            boundary,
            planarity_tol,
        } => Some(set_planar(boundary, *planarity_tol)),
        SurfacingOperation::SurfaceFillet { spec } => {
            Some(build_surface_fillet_with_trim(spec).map(|r| r.stitched_shell))
        }
        _ => None,
    }
}

pub(super) fn body_only_err(msg: &str) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    Err(PrimarySurfaceError::InvalidInput(format!(
        "{msg}; use build_body_model()"
    )))
}

fn extract_first_bspline(body: &BrepBodyModel) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let bs = body.faces[0]
        .surface
        .bspline
        .as_ref()
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("missing bspline".into()))?;
    NurbsSurfacePatch::from_bspline_surface_model(bs)
}

fn eval_plane_patch(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitivePlane {
        origin,
        u_axis,
        v_axis,
        width,
        height,
        degree,
        spans,
    } = op
    else {
        unreachable!();
    };
    primitive_plane_with_options(*origin, *u_axis, *v_axis, *width, *height, *degree, *spans)
}

fn eval_cylinder_patch(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveCylinder {
        origin,
        axis,
        radius,
        height,
        degree,
        spans,
        sweep,
        caps,
    } = op
    else {
        unreachable!();
    };
    if caps.unwrap_or(0) > 0 {
        return body_only_err("PrimitiveCylinder with caps produces a multi-face B-Rep body");
    }
    let body = primitive_cylinder_with_options(
        *origin, *axis, *radius, *height, *degree, *spans, *sweep, None,
    )?;
    extract_first_bspline(&body)
}

fn eval_sphere_patch(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveSphere {
        center,
        radius,
        degree,
        spans,
        sweep,
    } = op
    else {
        unreachable!();
    };
    primitive_sphere_with_options(*center, *radius, *degree, *spans, *sweep)
}

fn eval_cone_patch(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveCone {
        origin,
        axis,
        bottom_radius,
        top_radius,
        height,
        degree,
        spans,
        sweep,
        caps,
    } = op
    else {
        unreachable!();
    };
    if caps.unwrap_or(0) > 0 {
        return body_only_err("PrimitiveCone with caps produces a multi-face B-Rep body");
    }
    let body = primitive_cone_with_options(
        *origin,
        *axis,
        *bottom_radius,
        *top_radius,
        *height,
        *degree,
        *spans,
        *sweep,
        None,
    )?;
    extract_first_bspline(&body)
}

fn eval_torus_patch(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveTorus {
        center,
        axis,
        major_radius,
        minor_radius,
        degree,
        spans,
        sweep,
    } = op
    else {
        unreachable!();
    };
    primitive_torus_with_options(
        *center,
        *axis,
        *major_radius,
        *minor_radius,
        *degree,
        *spans,
        *sweep,
    )
}

fn eval_cylinder_body(op: &SurfacingOperation) -> Result<BrepBodyModel, String> {
    let SurfacingOperation::PrimitiveCylinder {
        origin,
        axis,
        radius,
        height,
        degree,
        spans,
        sweep,
        caps,
    } = op
    else {
        unreachable!();
    };
    primitive_cylinder_with_options(
        *origin, *axis, *radius, *height, *degree, *spans, *sweep, *caps,
    )
    .map_err(|e| e.to_string())
}

fn eval_cone_body(op: &SurfacingOperation) -> Result<BrepBodyModel, String> {
    let SurfacingOperation::PrimitiveCone {
        origin,
        axis,
        bottom_radius,
        top_radius,
        height,
        degree,
        spans,
        sweep,
        caps,
    } = op
    else {
        unreachable!();
    };
    primitive_cone_with_options(
        *origin,
        *axis,
        *bottom_radius,
        *top_radius,
        *height,
        *degree,
        *spans,
        *sweep,
        *caps,
    )
    .map_err(|e| e.to_string())
}

fn eval_cube_body(op: &SurfacingOperation) -> Result<BrepBodyModel, String> {
    let SurfacingOperation::PrimitiveCube {
        origin,
        size_x,
        size_y,
        size_z,
        degree,
        spans,
    } = op
    else {
        unreachable!();
    };
    primitive_cube_with_options(*origin, *size_x, *size_y, *size_z, *degree, *spans)
        .map_err(|e| e.to_string())
}
