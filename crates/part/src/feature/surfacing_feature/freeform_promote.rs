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
    let mut all_verts = Vec::new();
    let mut all_faces = Vec::new();
    for prim in &def.recipe().primitives {
        let (plane, center_cm, local_cage) = primitive_local_cage(&part, prim)?;
        append_world_cage(plane, center_cm, local_cage, &mut all_verts, &mut all_faces);
    }
    SubdCage::new(all_verts, all_faces).map_err(|e| e.to_string())
}

fn primitive_local_cage(
    snap: &PartEvalSnapshot,
    prim: &FreeformPrimitive,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    use FreeformPrimitive as P;
    match prim {
        P::Box(s) => box_local_cage(snap, s),
        P::Sphere(s) => sphere_spec_cage(snap, s),
        P::Quadball(s) => quadball_spec_cage(snap, s),
        P::Cylinder(s) => cylinder_local_cage(snap, s),
        P::Torus(s) => torus_local_cage(snap, s),
        P::Plane(s) => plane_local_cage(snap, s),
    }
}

fn sphere_spec_cage(
    snap: &PartEvalSnapshot,
    s: &crate::feature::freeform::FreeformSphereSpec,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    sphere_local_cage(
        snap,
        &s.plane,
        s.center_cm,
        s.radius_cm,
        (s.longitude / 4).max(2) as usize,
    )
}

fn quadball_spec_cage(
    snap: &PartEvalSnapshot,
    s: &crate::feature::freeform::FreeformQuadballSpec,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    sphere_local_cage(
        snap,
        &s.plane,
        s.center_cm,
        s.radius_cm,
        (s.faces as usize).max(2),
    )
}

fn sphere_local_cage(
    snapshot: &PartEvalSnapshot,
    plane: &WorkPlaneReference,
    center_cm: [f64; 2],
    radius_cm: f64,
    segs: usize,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    let cage = subd_sphere_cage(radius_cm, segs).map_err(|e| e.to_string())?;
    Ok((freeform_plane(snapshot, plane)?, center_cm, cage))
}

fn box_local_cage(
    snapshot: &PartEvalSnapshot,
    s: &crate::feature::freeform::FreeformBoxSpec,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    let (z0, z1) = match s.direction {
        FreeformBoxDirection::OneSide => (0.0, s.height_cm),
        FreeformBoxDirection::Symmetric => (-0.5 * s.height_cm, 0.5 * s.height_cm),
    };
    let counts = (
        (s.length_faces as usize).max(2),
        (s.width_faces as usize).max(2),
        (s.height_faces as usize).max(2),
    );
    let cage = box_subd_cage((s.length_cm, s.width_cm, z0, z1), counts)?;
    Ok((freeform_plane(snapshot, &s.plane)?, s.center_cm, cage))
}

fn plane_local_cage(
    snapshot: &PartEvalSnapshot,
    s: &crate::feature::freeform::FreeformPlaneSpec,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    let cage = plane_subd_cage(
        s.length_cm,
        s.width_cm,
        (s.length_faces as usize).max(2),
        (s.width_faces as usize).max(2),
    )?;
    Ok((freeform_plane(snapshot, &s.plane)?, s.center_cm, cage))
}

fn cylinder_local_cage(
    snapshot: &PartEvalSnapshot,
    s: &crate::feature::freeform::FreeformCylinderSpec,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    let (z0, z1) = match s.direction {
        FreeformCylinderDirection::OneSide => (0.0, s.height_cm),
        FreeformCylinderDirection::Symmetric => (-0.5 * s.height_cm, 0.5 * s.height_cm),
    };
    let prof = [[s.radius_cm, 0.0, z0], [s.radius_cm, 0.0, z1]];
    let cage = subd_revolve(
        &prof,
        [0.0; 3],
        [0.0, 0.0, 1.0],
        (s.diameter_faces as usize).max(6),
    )
    .map_err(|e| e.to_string())?;
    Ok((freeform_plane(snapshot, &s.plane)?, s.center_cm, cage))
}

fn torus_local_cage(
    snapshot: &PartEvalSnapshot,
    s: &crate::feature::freeform::FreeformTorusSpec,
) -> Result<(SketchPlane, [f64; 2], SubdCage), String> {
    let u = (s.radius_faces as usize).max(6);
    let v = (s.ring_faces as usize).max(4);
    let cage = subd_torus_cage(s.radius_cm, s.ring_cm, u, v).map_err(|e| e.to_string())?;
    Ok((freeform_plane(snapshot, &s.plane)?, s.center_cm, cage))
}

fn append_world_cage(
    plane: SketchPlane,
    center_cm: [f64; 2],
    local_cage: SubdCage,
    all_verts: &mut Vec<[f64; 3]>,
    all_faces: &mut Vec<Vec<usize>>,
) {
    let base_idx = all_verts.len();
    let (rec, n) = (plane.recipe(), plane.normal());
    let origin_world = plane_xy(rec.origin, rec.x_axis, rec.y_axis, center_cm);
    for v in local_cage.vertices {
        let on_plane = plane_xy(origin_world, rec.x_axis, rec.y_axis, [v[0], v[1]]);
        all_verts.push(vec3::add(on_plane, vec3::scale(n, v[2])));
    }
    for face in local_cage.faces {
        all_faces.push(face.into_iter().map(|i| i + base_idx).collect());
    }
}

fn plane_xy(origin: [f64; 3], x_axis: [f64; 3], y_axis: [f64; 3], xy: [f64; 2]) -> [f64; 3] {
    vec3::add(
        origin,
        vec3::add(vec3::scale(x_axis, xy[0]), vec3::scale(y_axis, xy[1])),
    )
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

struct BoxGrid {
    dims: (f64, f64, f64, f64),
    counts: (usize, usize, usize),
    verts: Vec<[f64; 3]>,
    idx_map: std::collections::BTreeMap<(usize, usize, usize), usize>,
}

impl BoxGrid {
    fn vert(&mut self, ix: usize, iy: usize, iz: usize) -> usize {
        if let Some(&id) = self.idx_map.get(&(ix, iy, iz)) {
            return id;
        }
        let (lx, ly, z0, z1) = self.dims;
        let (nx, ny, nz) = self.counts;
        let id = self.verts.len();
        self.verts.push([
            -0.5 * lx + lx * (ix as f64 / nx as f64),
            -0.5 * ly + ly * (iy as f64 / ny as f64),
            z0 + (z1 - z0) * (iz as f64 / nz as f64),
        ]);
        self.idx_map.insert((ix, iy, iz), id);
        id
    }

    fn push_quad(&mut self, faces: &mut Vec<Vec<usize>>, corners: [(usize, usize, usize); 4]) {
        faces.push(corners.map(|(x, y, z)| self.vert(x, y, z)).to_vec());
    }

    fn push_quad_pair(
        &mut self,
        faces: &mut Vec<Vec<usize>>,
        a: [(usize, usize, usize); 4],
        b: [(usize, usize, usize); 4],
    ) {
        self.push_quad(faces, a);
        self.push_quad(faces, b);
    }
}

fn box_subd_cage(
    dims: (f64, f64, f64, f64),
    counts: (usize, usize, usize),
) -> Result<SubdCage, String> {
    let mut g = BoxGrid {
        dims,
        counts,
        verts: Vec::new(),
        idx_map: Default::default(),
    };
    let mut faces = Vec::new();
    push_box_z_faces(&mut g, &mut faces);
    push_box_xz_faces(&mut g, &mut faces);
    push_box_yz_faces(&mut g, &mut faces);
    SubdCage::new(g.verts, faces).map_err(|e| e.to_string())
}

fn push_box_z_faces(g: &mut BoxGrid, faces: &mut Vec<Vec<usize>>) {
    let (nx, ny, nz) = g.counts;
    for iy in 0..ny {
        for ix in 0..nx {
            let bot = [
                (ix, iy, 0),
                (ix, iy + 1, 0),
                (ix + 1, iy + 1, 0),
                (ix + 1, iy, 0),
            ];
            let top = [
                (ix, iy, nz),
                (ix + 1, iy, nz),
                (ix + 1, iy + 1, nz),
                (ix, iy + 1, nz),
            ];
            g.push_quad_pair(faces, bot, top);
        }
    }
}

fn push_box_xz_faces(g: &mut BoxGrid, faces: &mut Vec<Vec<usize>>) {
    let (nx, ny, nz) = g.counts;
    for iz in 0..nz {
        for ix in 0..nx {
            let a = [
                (ix, 0, iz),
                (ix + 1, 0, iz),
                (ix + 1, 0, iz + 1),
                (ix, 0, iz + 1),
            ];
            let b = [
                (ix, ny, iz),
                (ix, ny, iz + 1),
                (ix + 1, ny, iz + 1),
                (ix + 1, ny, iz),
            ];
            g.push_quad_pair(faces, a, b);
        }
    }
}

fn push_box_yz_faces(g: &mut BoxGrid, faces: &mut Vec<Vec<usize>>) {
    let (nx, ny, nz) = g.counts;
    for iz in 0..nz {
        for iy in 0..ny {
            let a = [
                (0, iy, iz),
                (0, iy, iz + 1),
                (0, iy + 1, iz + 1),
                (0, iy + 1, iz),
            ];
            let b = [
                (nx, iy, iz),
                (nx, iy + 1, iz),
                (nx, iy + 1, iz + 1),
                (nx, iy, iz + 1),
            ];
            g.push_quad_pair(faces, a, b);
        }
    }
}

fn plane_subd_cage(lx: f64, ly: f64, nx: usize, ny: usize) -> Result<SubdCage, String> {
    let mut verts = Vec::with_capacity((nx + 1) * (ny + 1));
    for iy in 0..=ny {
        let y = -0.5 * ly + ly * (iy as f64 / ny as f64);
        for ix in 0..=nx {
            verts.push([-0.5 * lx + lx * (ix as f64 / nx as f64), y, 0.0]);
        }
    }
    let mut faces = Vec::with_capacity(nx * ny);
    for iy in 0..ny {
        for ix in 0..nx {
            let a = iy * (nx + 1) + ix;
            faces.push(vec![a, a + 1, a + nx + 2, a + nx + 1]);
        }
    }
    SubdCage::new(verts, faces).map_err(|e| e.to_string())
}
