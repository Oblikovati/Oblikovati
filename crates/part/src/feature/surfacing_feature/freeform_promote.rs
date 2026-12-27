// SPDX-License-Identifier: GPL-2.0-only
//! Freeform-to-SubD cage conversion and `NonParametricBase` analytic-to-NURBS face promotion
//! (#4248, #4251, #4257, #4261).

use crate::eval_source::PartEvalSnapshot;
use crate::feature::{
    freeform::{
        FreeformBoxDirection, FreeformCylinderDirection, FreeformDefinition, FreeformPrimitive,
    },
    non_parametric_base::BrepBodyModel,
    work_plane::{WorkPlaneReference, WorkPlaneResolver},
};
use crate::history::DocumentSnapshot;
use crate::sketch::SketchPlane;
use crate::surfacing::{
    primary_surfaces::{
        NurbsSurfacePatch, primitive_cone_with_options, primitive_cylinder_with_options,
        primitive_plane, primitive_sphere, primitive_torus,
    },
    subd::{SubdCage, subd_revolve, subd_sphere_cage, subd_to_nurbs_patches, subd_torus_cage},
};
use crate::vec3;

/// Convert an authored `Freeform` feature's primitives into a quad `SubdCage` in world coordinates.
/// Shared by analytic-to-NURBS promotion and automation `convertFreeformToNurbs` / `surfaceFromSubdiv`.
pub fn freeform_to_subd_cage<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    def: &FreeformDefinition,
) -> Result<SubdCage, String> {
    let part = snapshot.to_part_eval_snapshot();
    let snapshot = &part;
    let resolve_plane = |reference: &WorkPlaneReference| freeform_plane(snapshot, reference);
    let mut all_verts: Vec<[f64; 3]> = Vec::new();
    let mut all_faces: Vec<Vec<usize>> = Vec::new();
    for prim in &def.recipe().primitives {
        let (plane, center_cm, local_cage) = match prim {
            FreeformPrimitive::Box(s) => {
                let (z0, z1) = match s.direction {
                    FreeformBoxDirection::OneSide => (0.0, s.height_cm),
                    FreeformBoxDirection::Symmetric => (-0.5 * s.height_cm, 0.5 * s.height_cm),
                };
                let cage = box_subd_cage(
                    s.length_cm,
                    s.width_cm,
                    z0,
                    z1,
                    (s.length_faces as usize).max(2),
                    (s.width_faces as usize).max(2),
                    (s.height_faces as usize).max(2),
                )?;
                (resolve_plane(&s.plane)?, s.center_cm, cage)
            }
            FreeformPrimitive::Sphere(s) => {
                let segs = (s.longitude / 4).max(2) as usize;
                let cage = subd_sphere_cage(s.radius_cm, segs).map_err(|e| e.to_string())?;
                (resolve_plane(&s.plane)?, s.center_cm, cage)
            }
            FreeformPrimitive::Quadball(s) => {
                let segs = (s.faces as usize).max(2);
                let cage = subd_sphere_cage(s.radius_cm, segs).map_err(|e| e.to_string())?;
                (resolve_plane(&s.plane)?, s.center_cm, cage)
            }
            FreeformPrimitive::Cylinder(s) => {
                let (z0, z1) = match s.direction {
                    FreeformCylinderDirection::OneSide => (0.0, s.height_cm),
                    FreeformCylinderDirection::Symmetric => (-0.5 * s.height_cm, 0.5 * s.height_cm),
                };
                let segs = (s.diameter_faces as usize).max(6);
                let prof = [[s.radius_cm, 0.0, z0], [s.radius_cm, 0.0, z1]];
                let cage = subd_revolve(&prof, [0.0; 3], [0.0, 0.0, 1.0], segs)
                    .map_err(|e| e.to_string())?;
                (resolve_plane(&s.plane)?, s.center_cm, cage)
            }
            FreeformPrimitive::Torus(s) => {
                let u_segs = (s.radius_faces as usize).max(6);
                let v_segs = (s.ring_faces as usize).max(4);
                let cage = subd_torus_cage(s.radius_cm, s.ring_cm, u_segs, v_segs)
                    .map_err(|e| e.to_string())?;
                (resolve_plane(&s.plane)?, s.center_cm, cage)
            }
            FreeformPrimitive::Plane(s) => {
                let cage = plane_subd_cage(
                    s.length_cm,
                    s.width_cm,
                    (s.length_faces as usize).max(2),
                    (s.width_faces as usize).max(2),
                )?;
                (resolve_plane(&s.plane)?, s.center_cm, cage)
            }
        };
        let base_idx = all_verts.len();
        let rec = plane.recipe();
        let n = plane.normal();
        let origin_world = vec3::add(
            rec.origin,
            vec3::add(
                vec3::scale(rec.x_axis, center_cm[0]),
                vec3::scale(rec.y_axis, center_cm[1]),
            ),
        );
        for v in local_cage.vertices {
            let world = vec3::add(
                origin_world,
                vec3::add(
                    vec3::add(vec3::scale(rec.x_axis, v[0]), vec3::scale(rec.y_axis, v[1])),
                    vec3::scale(n, v[2]),
                ),
            );
            all_verts.push(world);
        }
        for face in local_cage.faces {
            all_faces.push(face.into_iter().map(|i| i + base_idx).collect());
        }
    }
    SubdCage::new(all_verts, all_faces).map_err(|e| e.to_string())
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

pub(crate) fn promote_freeform_face(
    snapshot: &DocumentSnapshot,
    def: &FreeformDefinition,
    target: (usize, Option<&str>),
    owner_name: (crate::feature::FeatureId, &str),
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let cage = freeform_to_subd_cage(snapshot, def)?;
    let conv = subd_to_nurbs_patches(&cage, 1).map_err(|e| e.to_string())?;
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
    let tags = &["freeform-surface", "freeform"];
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
    let origin = slice_to_pt3(face.surface.origin.as_deref(), [0.0; 3]);
    let normal = slice_to_pt3(face.surface.normal.as_deref(), [0.0, 0.0, 1.0]);
    let axis = slice_to_pt3(face.surface.axis.as_deref(), normal);
    let patch = match face.surface.kind.as_str() {
        "plane" => {
            let (u_ax, v_ax) = orthonormal_basis(normal);
            let (lo, hi) = brep_body_bounds(body);
            let w = vec3::dot(vec3::sub(hi, lo), u_ax).abs().max(1.0);
            let h = vec3::dot(vec3::sub(hi, lo), v_ax).abs().max(1.0);
            primitive_plane(origin, u_ax, v_ax, w, h).map_err(|e| e.to_string())?
        }
        "cylinder" => {
            let (lo, hi) = brep_body_bounds(body);
            let h = vec3::dot(vec3::sub(hi, lo), axis).abs().max(1.0);
            let cyl = primitive_cylinder_with_options(
                origin,
                axis,
                face.surface.radius.max(1e-3),
                h,
                None,
                None,
                None,
                None,
            )
            .map_err(|e| e.to_string())?;
            first_bspline_patch(&cyl)?
        }
        "cone" => {
            let (lo, hi) = brep_body_bounds(body);
            let h = vec3::dot(vec3::sub(hi, lo), axis).abs().max(1.0);
            let r0 = face.surface.radius.max(1e-3);
            let r1 = (r0 + h * face.surface.half_angle.tan()).max(0.0);
            let cone = primitive_cone_with_options(origin, axis, r0, r1, h, None, None, None, None)
                .map_err(|e| e.to_string())?;
            first_bspline_patch(&cone)?
        }
        "sphere" => {
            primitive_sphere(origin, face.surface.radius.max(1e-3)).map_err(|e| e.to_string())?
        }
        "torus" => primitive_torus(
            origin,
            axis,
            face.surface.major_radius.max(1e-3),
            face.surface.minor_radius.max(1e-4),
        )
        .map_err(|e| e.to_string())?,
        other => {
            return Err(format!(
                "referenced feature {name:?}: unsupported analytic face surface kind {other:?}"
            ));
        }
    };
    Ok((patch, None))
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

fn box_subd_cage(
    lx: f64,
    ly: f64,
    z0: f64,
    z1: f64,
    nx: usize,
    ny: usize,
    nz: usize,
) -> Result<SubdCage, String> {
    let (hx, hy) = (0.5 * lx, 0.5 * ly);
    let mut verts: Vec<[f64; 3]> = Vec::new();
    let mut idx_map = std::collections::BTreeMap::<(usize, usize, usize), usize>::new();
    let mut vert_id = |ix: usize, iy: usize, iz: usize| -> usize {
        if let Some(&id) = idx_map.get(&(ix, iy, iz)) {
            return id;
        }
        let id = verts.len();
        verts.push([
            -hx + lx * (ix as f64 / nx as f64),
            -hy + ly * (iy as f64 / ny as f64),
            z0 + (z1 - z0) * (iz as f64 / nz as f64),
        ]);
        idx_map.insert((ix, iy, iz), id);
        id
    };
    let mut faces = Vec::new();
    for iy in 0..ny {
        for ix in 0..nx {
            faces.push(vec![
                vert_id(ix, iy, 0),
                vert_id(ix, iy + 1, 0),
                vert_id(ix + 1, iy + 1, 0),
                vert_id(ix + 1, iy, 0),
            ]);
            faces.push(vec![
                vert_id(ix, iy, nz),
                vert_id(ix + 1, iy, nz),
                vert_id(ix + 1, iy + 1, nz),
                vert_id(ix, iy + 1, nz),
            ]);
        }
    }
    for iz in 0..nz {
        for ix in 0..nx {
            faces.push(vec![
                vert_id(ix, 0, iz),
                vert_id(ix + 1, 0, iz),
                vert_id(ix + 1, 0, iz + 1),
                vert_id(ix, 0, iz + 1),
            ]);
            faces.push(vec![
                vert_id(ix, ny, iz),
                vert_id(ix, ny, iz + 1),
                vert_id(ix + 1, ny, iz + 1),
                vert_id(ix + 1, ny, iz),
            ]);
        }
        for iy in 0..ny {
            faces.push(vec![
                vert_id(0, iy, iz),
                vert_id(0, iy, iz + 1),
                vert_id(0, iy + 1, iz + 1),
                vert_id(0, iy + 1, iz),
            ]);
            faces.push(vec![
                vert_id(nx, iy, iz),
                vert_id(nx, iy + 1, iz),
                vert_id(nx, iy + 1, iz + 1),
                vert_id(nx, iy, iz + 1),
            ]);
        }
    }
    SubdCage::new(verts, faces).map_err(|e| e.to_string())
}

fn plane_subd_cage(lx: f64, ly: f64, nx: usize, ny: usize) -> Result<SubdCage, String> {
    let mut verts = Vec::with_capacity((nx + 1) * (ny + 1));
    for iy in 0..=ny {
        let y = -0.5 * ly + ly * (iy as f64 / ny as f64);
        for ix in 0..=nx {
            let x = -0.5 * lx + lx * (ix as f64 / nx as f64);
            verts.push([x, y, 0.0]);
        }
    }
    let mut faces = Vec::with_capacity(nx * ny);
    for iy in 0..ny {
        for ix in 0..nx {
            let a = iy * (nx + 1) + ix;
            let b = a + 1;
            let c = b + (nx + 1);
            let d = a + (nx + 1);
            faces.push(vec![a, b, c, d]);
        }
    }
    SubdCage::new(verts, faces).map_err(|e| e.to_string())
}
