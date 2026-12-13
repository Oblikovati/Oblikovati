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

pub(super) fn prim_a(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::PrimitivePlane { .. } => eval_plane_op(op),
        SurfacingOperation::PrimitiveSphere { .. } => eval_sphere_op(op),
        SurfacingOperation::PrimitiveTorus { .. } => eval_torus_op(op),
        _ => unexpected_variant_err("primitive basic"),
    }
}

pub(super) fn prim_b(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::PrimitiveCylinder { .. } => eval_cylinder_op(op),
        SurfacingOperation::PrimitiveCone { .. } => eval_cone_op(op),
        _ => unexpected_variant_err("primitive capped"),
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
        return unexpected_variant_err("plane");
    };
    primitive_plane_with_options(*origin, *u_axis, *v_axis, *width, *height, *degree, *spans)
}

fn eval_sphere_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveSphere {
        center,
        radius,
        degree,
        spans,
        sweep,
    } = op
    else {
        return unexpected_variant_err("sphere");
    };
    primitive_sphere_with_options(*center, *radius, *degree, *spans, *sweep)
}

fn eval_torus_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveTorus {
        center: c,
        axis: a,
        major_radius: r_maj,
        minor_radius: r_min,
        degree: d,
        spans: s,
        sweep: w,
    } = op
    else {
        return unexpected_variant_err("torus");
    };
    primitive_torus_with_options(*c, *a, *r_maj, *r_min, *d, *s, *w)
}

fn eval_cylinder_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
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
        return unexpected_variant_err("cylinder");
    };
    let input = build_cylinder_input(
        (*origin, *axis, *radius, *height),
        (*degree, *spans, *sweep, *caps),
    );
    eval_cylinder_patch(input)
}

fn build_cylinder_input(
    geom: ([f64; 3], [f64; 3], f64, f64),
    opts: (Option<usize>, Option<usize>, Option<f64>, Option<u8>),
) -> CylinderPatchInput {
    CylinderPatchInput {
        origin: geom.0,
        axis: geom.1,
        radius: geom.2,
        height: geom.3,
        degree: opts.0,
        spans: opts.1,
        sweep: opts.2,
        caps: opts.3,
    }
}

fn eval_cone_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::PrimitiveCone {
        origin: o,
        axis: a,
        bottom_radius: r0,
        top_radius: r1,
        height: h,
        degree: d,
        spans: s,
        sweep: w,
        caps: c,
    } = op
    else {
        return unexpected_variant_err("cone");
    };
    eval_cone_patch(build_cone_input((*o, *a, *r0, *r1, *h), (*d, *s, *w, *c)))
}

fn build_cone_input(
    geom: ([f64; 3], [f64; 3], f64, f64, f64),
    opts: (Option<usize>, Option<usize>, Option<f64>, Option<u8>),
) -> ConePatchInput {
    ConePatchInput {
        origin: geom.0,
        axis: geom.1,
        bottom_radius: geom.2,
        top_radius: geom.3,
        height: geom.4,
        degree: opts.0,
        spans: opts.1,
        sweep: opts.2,
        caps: opts.3,
    }
}
