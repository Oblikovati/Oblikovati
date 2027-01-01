// SPDX-License-Identifier: GPL-2.0-only
//! Primitive surface and B-Rep body evaluation helpers for `SurfacingOperation`.

use super::SurfacingOperation;
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::advanced_ops::set_planar;
use crate::surfacing::fillets_blends::build_surface_fillet_with_trim;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, no_pole_sphere_body, primitive_cone_with_options,
    primitive_cube_with_options, primitive_cylinder_with_options,
};

pub(super) struct CylinderPatchInput {
    pub origin: [f64; 3],
    pub axis: [f64; 3],
    pub radius: f64,
    pub height: f64,
    pub degree: Option<usize>,
    pub spans: Option<usize>,
    pub sweep: Option<f64>,
    pub caps: Option<u8>,
}

pub(super) struct ConePatchInput {
    pub origin: [f64; 3],
    pub axis: [f64; 3],
    pub bottom_radius: f64,
    pub top_radius: f64,
    pub height: f64,
    pub degree: Option<usize>,
    pub spans: Option<usize>,
    pub sweep: Option<f64>,
    pub caps: Option<u8>,
}

pub(super) fn body_only_err(msg: &str) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    Err(PrimarySurfaceError::InvalidInput(format!(
        "{msg}; use build_body_model()"
    )))
}

fn extract_first_bspline(body: &BrepBodyModel) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let face = body
        .faces
        .first()
        .cloned()
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("expected primitive face".into()))?;
    let bs = face
        .surface
        .bspline
        .as_ref()
        .ok_or_else(|| PrimarySurfaceError::InvalidInput("missing bspline".into()))?;
    NurbsSurfacePatch::from_bspline_surface_model(bs)
}

pub(super) fn eval_cylinder_patch(
    c: CylinderPatchInput,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if c.caps.unwrap_or(0) > 0 {
        return body_only_err("PrimitiveCylinder with caps produces a multi-face B-Rep body");
    }
    let body = primitive_cylinder_with_options(
        c.origin, c.axis, c.radius, c.height, c.degree, c.spans, c.sweep, None,
    )?;
    extract_first_bspline(&body)
}

pub(super) fn eval_cone_patch(c: ConePatchInput) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if c.caps.unwrap_or(0) > 0 {
        return body_only_err("PrimitiveCone with caps produces a multi-face B-Rep body");
    }
    let body = primitive_cone_with_options(
        c.origin,
        c.axis,
        c.bottom_radius,
        c.top_radius,
        c.height,
        c.degree,
        c.spans,
        c.sweep,
        None,
    )?;
    extract_first_bspline(&body)
}

pub(super) fn eval_primitive_body(
    op: &SurfacingOperation,
) -> Option<Result<BrepBodyModel, String>> {
    if let Some(res) = try_eval_cylinder_body(op).or_else(|| try_eval_cone_body(op)) {
        return Some(res);
    }
    if let Some(res) = try_eval_cube_body(op).or_else(|| try_eval_no_pole_sphere(op)) {
        return Some(res);
    }
    match op {
        SurfacingOperation::SetPlanar { planarity_tol, .. } => {
            Some(set_planar(&op.planar_loops()?, *planarity_tol))
        }
        SurfacingOperation::SurfaceFillet { spec } => {
            Some(build_surface_fillet_with_trim(spec).map(|r| r.stitched_shell))
        }
        _ => None,
    }
}

fn try_eval_cylinder_body(op: &SurfacingOperation) -> Option<Result<BrepBodyModel, String>> {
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
        return None;
    };
    let res = primitive_cylinder_with_options(
        *origin, *axis, *radius, *height, *degree, *spans, *sweep, *caps,
    );
    Some(res.map_err(|e| e.to_string()))
}

fn try_eval_cone_body(op: &SurfacingOperation) -> Option<Result<BrepBodyModel, String>> {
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
        return None;
    };
    let res = primitive_cone_with_options(*o, *a, *r0, *r1, *h, *d, *s, *w, *c);
    Some(res.map_err(|e| e.to_string()))
}

fn try_eval_no_pole_sphere(op: &SurfacingOperation) -> Option<Result<BrepBodyModel, String>> {
    let SurfacingOperation::PrimitiveSphere {
        center,
        radius,
        no_poles: true,
        ..
    } = op
    else {
        return None;
    };
    Some(no_pole_sphere_body(*center, *radius).map_err(|e| e.to_string()))
}

fn try_eval_cube_body(op: &SurfacingOperation) -> Option<Result<BrepBodyModel, String>> {
    let SurfacingOperation::PrimitiveCube {
        origin,
        size_x,
        size_y,
        size_z,
        degree,
        spans,
    } = op
    else {
        return None;
    };
    let res = primitive_cube_with_options(*origin, *size_x, *size_y, *size_z, *degree, *spans);
    Some(res.map_err(|e| e.to_string()))
}
