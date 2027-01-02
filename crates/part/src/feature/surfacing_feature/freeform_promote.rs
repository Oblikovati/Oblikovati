// SPDX-License-Identifier: GPL-2.0-only
//! Freeform-to-SubD cage conversion and `NonParametricBase` analytic-to-NURBS face promotion
//! (#4248, #4251, #4257, #4261).

use crate::eval_source::PartEvalSnapshot;
use crate::feature::{
    freeform::FreeformDefinition,
    non_parametric_base::BrepBodyModel,
    work_axis::{WorkAxisReference, WorkAxisReferenceExt},
    work_plane::{WorkPlaneReference, WorkPlaneResolver},
};
use crate::history::DocumentSnapshot;
use crate::sketch::SketchPlane;
use crate::surfacing::{
    primary_surfaces::{
        NurbsSurfacePatch, primitive_cone_with_options, primitive_cylinder_with_options,
        primitive_plane, primitive_sphere, primitive_torus,
    },
    subd::{SubdCage, subd_to_nurbs_patches},
};
use crate::vec3;

use super::{
    form_names::FORM_TAG,
    primitive_cages::{edited_cage, form_cage},
};

/// Convert an authored `Freeform` feature into its `SubdCage` in world coordinates.
/// Shared by analytic-to-NURBS promotion and automation `convertFreeformToNurbs` / `surfaceFromSubdiv`.
pub fn freeform_to_subd_cage<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    def: &FreeformDefinition,
) -> Result<SubdCage, String> {
    let part = snapshot.to_part_eval_snapshot();
    let form = def.resolve(
        |plane| freeform_plane(&part, plane),
        |axis| freeform_axis(&part, axis),
    )?;
    form_cage(&form)
}

/// The plane of a freeform shape. A plane that has no position here is refused: a shape on another
/// plane would be a wrong result without a message.
fn freeform_plane(
    snapshot: &PartEvalSnapshot,
    reference: &WorkPlaneReference,
) -> Result<SketchPlane, String> {
    let refused = |cause: String| {
        format!("freeform on {reference:?}: expected a plane that has a position, got {cause}")
    };
    match reference {
        WorkPlaneReference::Origin(origin) => Ok(SketchPlane::from_origin(*origin)),
        WorkPlaneReference::Feature(id) => {
            let geometry = &snapshot.work_geometry;
            let planes = geometry.evaluate_work_geometry(&snapshot.parameters);
            let planes = planes.map_err(|cause| refused(cause.to_string()))?;
            planes
                .plane(*id)
                .map_err(|cause| refused(cause.to_string()))
        }
        _ => Err(refused("the face of a body".into())),
    }
}

fn freeform_axis(
    snapshot: &PartEvalSnapshot,
    reference: WorkAxisReference,
) -> Result<[f64; 3], String> {
    let geometry = &snapshot.work_geometry;
    let datums = geometry.evaluate_work_geometry(&snapshot.parameters);
    let datums = datums.map_err(|cause| cause.to_string())?;
    let line = reference.line(&datums).map_err(|cause| cause.to_string())?;
    Ok(line.direction())
}

pub(crate) fn promote_freeform_face(
    snapshot: &DocumentSnapshot,
    def: &FreeformDefinition,
    target: (usize, Option<&str>),
    owner_name: (crate::feature::FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    // The same faces as in the body, because a key has the number of a face in the body.
    let edits = snapshot.freeform_cages.get(&owner_name.0.0);
    let (cage, level) = edited_cage(freeform_to_subd_cage(snapshot, def)?, edits);
    let conv = subd_to_nurbs_patches(&cage, level).map_err(|e| e.to_string())?;
    let idx = resolve_freeform_face_idx(conv.patches.len(), target, owner_name)?;
    let n = conv.patches.len();
    let patch = conv
        .patches
        .get(idx)
        .cloned()
        .ok_or_else(|| format!("freeform face {idx} out of 0..{n}"))?;
    Ok((patch, Some(conv.brep_body)))
}

fn resolve_freeform_face_idx(
    len: usize,
    (face_index, ref_key): (usize, Option<&str>),
    (owner, name): (crate::feature::FeatureId, &str),
) -> Result<usize, String> {
    let tags = &[FORM_TAG];
    super::inputs_face_key::resolve_tagged_face_index(len, tags, name, face_index, ref_key, owner)
}

pub(crate) fn promote_brep_body_face(
    body: &BrepBodyModel,
    face_index: usize,
    name: &str,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let face = body.faces.get(face_index).ok_or_else(|| {
        format!(
            "referenced feature {name:?}: face_index {face_index} out of range 0..{}",
            body.faces.len()
        )
    })?;
    if let Some(bs) = face.surface.bspline.as_ref() {
        let patch = NurbsSurfacePatch::from_bspline_surface_model(bs).map_err(|e| e.to_string())?;
        let has_trims = body.faces.iter().any(|f| !f.loops.is_empty());
        return Ok((patch, has_trims.then(|| body.clone())));
    }
    promote_analytic_surface(body, &face.surface, name).map(|p| (p, None))
}

fn promote_analytic_surface(
    body: &BrepBodyModel,
    surface: &crate::feature::non_parametric_base::BrepSurfaceModel,
    name: &str,
) -> Result<NurbsSurfacePatch, String> {
    let origin = slice_to_pt3(surface.origin.as_deref(), [0.0; 3]);
    let normal = slice_to_pt3(surface.normal.as_deref(), [0.0, 0.0, 1.0]);
    let axis = slice_to_pt3(surface.axis.as_deref(), normal);
    match surface.kind.as_str() {
        "plane" => promote_plane_surface(body, origin, normal),
        "cylinder" => promote_cylinder_surface(body, origin, axis, surface.radius),
        "cone" => promote_cone_surface(body, origin, axis, surface.radius, surface.half_angle),
        "sphere" => primitive_sphere(origin, surface.radius.max(1e-3)).map_err(|e| e.to_string()),
        "torus" => promote_torus_surface(origin, axis, surface.major_radius, surface.minor_radius),
        other => Err(format!(
            "referenced feature {name:?}: unsupported analytic face surface kind {other:?}"
        )),
    }
}

fn promote_torus_surface(
    origin: [f64; 3],
    axis: [f64; 3],
    major: f64,
    minor: f64,
) -> Result<NurbsSurfacePatch, String> {
    primitive_torus(origin, axis, major.max(1e-3), minor.max(1e-4)).map_err(|e| e.to_string())
}

fn promote_plane_surface(
    body: &BrepBodyModel,
    origin: [f64; 3],
    normal: [f64; 3],
) -> Result<NurbsSurfacePatch, String> {
    let (u_ax, v_ax) = orthonormal_basis(normal);
    let (lo, hi) = brep_body_bounds(body);
    let w = vec3::dot(vec3::sub(hi, lo), u_ax).abs().max(1.0);
    let h = vec3::dot(vec3::sub(hi, lo), v_ax).abs().max(1.0);
    primitive_plane(origin, u_ax, v_ax, w, h).map_err(|e| e.to_string())
}

fn promote_cylinder_surface(
    body: &BrepBodyModel,
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
) -> Result<NurbsSurfacePatch, String> {
    let (lo, hi) = brep_body_bounds(body);
    let h = vec3::dot(vec3::sub(hi, lo), axis).abs().max(1.0);
    let cyl =
        primitive_cylinder_with_options(origin, axis, radius.max(1e-3), h, None, None, None, None)
            .map_err(|e| e.to_string())?;
    first_bspline_patch(&cyl)
}

fn promote_cone_surface(
    body: &BrepBodyModel,
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    half_angle: f64,
) -> Result<NurbsSurfacePatch, String> {
    let (lo, hi) = brep_body_bounds(body);
    let h = vec3::dot(vec3::sub(hi, lo), axis).abs().max(1.0);
    let r0 = radius.max(1e-3);
    let r1 = (r0 + h * half_angle.tan()).max(0.0);
    let cone = primitive_cone_with_options(origin, axis, r0, r1, h, None, None, None, None)
        .map_err(|e| e.to_string())?;
    first_bspline_patch(&cone)
}

pub(crate) fn first_bspline_patch(body: &BrepBodyModel) -> Result<NurbsSurfacePatch, String> {
    let bs = body
        .faces
        .first()
        .and_then(|f| f.surface.bspline.as_ref())
        .ok_or_else(|| "promoted body has no NURBS face".to_string())?;
    NurbsSurfacePatch::from_bspline_surface_model(bs).map_err(|e| e.to_string())
}

fn slice_to_pt3(s: Option<&[f64]>, default: [f64; 3]) -> [f64; 3] {
    match s {
        Some(v) if v.len() >= 3 => [v[0], v[1], v[2]],
        _ => default,
    }
}

fn orthonormal_basis(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let n = vec3::normalize(normal, crate::tolerances::SINGULARITY_TOL).unwrap_or([0.0, 0.0, 1.0]);
    let hint = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = vec3::normalize(vec3::cross(hint, n), crate::tolerances::SINGULARITY_TOL)
        .unwrap_or([1.0, 0.0, 0.0]);
    let v = vec3::cross(n, u);
    (u, v)
}

fn brep_body_bounds(body: &BrepBodyModel) -> ([f64; 3], [f64; 3]) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for v in &body.vertices {
        if v.position.len() >= 3 {
            for k in 0..3 {
                lo[k] = lo[k].min(v.position[k]);
                hi[k] = hi[k].max(v.position[k]);
            }
        }
    }
    if !lo[0].is_finite() {
        return ([0.0; 3], [1.0; 3]);
    }
    (lo, hi)
}
