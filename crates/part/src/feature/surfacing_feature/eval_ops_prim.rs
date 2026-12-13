// SPDX-License-Identifier: GPL-2.0-only
//! Primitive patch and body-only dispatch helpers for `SurfacingOperation` (#4251, #4252).

use super::SurfacingOperation;
use super::eval_ops::unexpected_variant_err;
use super::eval_primitives::{
    ConePatchInput, CylinderPatchInput, body_only_err, eval_cone_patch, eval_cylinder_patch,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_plane_with_options,
    primitive_sphere_with_options, primitive_torus_with_options,
};

pub(super) fn eval_primitive_surface_op(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::PrimitivePlane { .. } => eval_plane_op(op),
        SurfacingOperation::PrimitiveSphere { .. } => eval_sphere_op(op),
        SurfacingOperation::PrimitiveTorus { .. } => eval_torus_op(op),
        SurfacingOperation::PrimitiveCylinder { .. } => eval_cylinder_op(op),
        SurfacingOperation::PrimitiveCone { .. } => eval_cone_op(op),
        _ => unexpected_variant_err("primitive surface"),
    }
}

pub(super) fn eval_body_only(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let msg = match op {
        SurfacingOperation::PrimitiveCube { .. } => "PrimitiveCube produces a 6-face B-Rep body",
        SurfacingOperation::SetPlanar { .. } => "SetPlanar produces a trimmed B-Rep body",
        SurfacingOperation::TrimSurface { .. } => "TrimSurface produces a trimmed B-Rep body",
        SurfacingOperation::UntrimSurface { .. } => "UntrimSurface operates on a B-Rep body",
        SurfacingOperation::SubdSurface { .. } => {
            "SubdSurface produces a multi-patch NURBS B-Rep body"
        }
        SurfacingOperation::Curve3D { .. } => "Curve3D produces a 0-face 3D wire B-Rep body",
        _ => "operation produces a B-Rep body",
    };
    body_only_err(msg)
}

fn eval_plane_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let &SurfacingOperation::PrimitivePlane {
        origin,
        u_axis,
        v_axis,
        width,
        height,
        degree,
        spans,
    } = op
    else {
        return unexpected_variant_err("plane");
    };
    primitive_plane_with_options(origin, u_axis, v_axis, width, height, degree, spans)
}

fn eval_sphere_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let &SurfacingOperation::PrimitiveSphere {
        center,
        radius,
        degree,
        spans,
        sweep,
    } = op
    else {
        return unexpected_variant_err("sphere");
    };
    primitive_sphere_with_options(center, radius, degree, spans, sweep)
}

fn eval_torus_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let &SurfacingOperation::PrimitiveTorus {
        center,
        axis,
        major_radius,
        minor_radius,
        degree,
        spans,
        sweep,
    } = op
    else {
        return unexpected_variant_err("torus");
    };
    primitive_torus_with_options(
        center,
        axis,
        major_radius,
        minor_radius,
        degree,
        spans,
        sweep,
    )
}

fn eval_cylinder_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let &SurfacingOperation::PrimitiveCylinder {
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
        return unexpected_variant_err("cylinder");
    };
    eval_cylinder_patch(CylinderPatchInput {
        origin,
        axis,
        radius,
        height,
        degree,
        spans,
        sweep,
        caps,
    })
}

fn eval_cone_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let &SurfacingOperation::PrimitiveCone {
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
        return unexpected_variant_err("cone");
    };
    eval_cone_patch(ConePatchInput {
        origin,
        axis,
        bottom_radius,
        top_radius,
        height,
        degree,
        spans,
        sweep,
        caps,
    })
}
