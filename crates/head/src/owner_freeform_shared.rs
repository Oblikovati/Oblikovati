// SPDX-License-Identifier: GPL-2.0-only
//! Shared 3D vector, mesh triangle, additive preview, and primitive commit helpers for Freeform tools.
use super::{
    bridge_mesh::{FreeformQuadFace, extract_box_control_faces},
    mesh::intersect_ray_with_plane,
};
use oblikovati_automation::{PreparedFreeform, append_freeform_primitive};
use oblikovati_gui::GuiOriginPlaneKind;
use oblikovati_model::{
    feature::{
        FeatureId,
        freeform::{FreeformBoxSpec, FreeformPrimitive},
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    history::DocumentSnapshot,
    sketch::SketchPlane,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};

pub(in crate::owner) fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(in crate::owner) fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(in crate::owner) fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(in crate::owner) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(in crate::owner) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(in crate::owner) fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

pub(in crate::owner) fn normalize3(a: [f64; 3]) -> [f64; 3] {
    let n = len3(a);
    if n > 1e-12 {
        scale3(a, 1.0 / n)
    } else {
        [0.0, 0.0, 1.0]
    }
}

pub(in crate::owner) fn midpoint3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(in crate::owner) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    len3(sub3(a, b))
}

pub(in crate::owner) fn world_to_plane_local(
    plane: &SketchPlane,
    center_cm: [f64; 2],
    world: [f64; 3],
) -> [f64; 3] {
    let recipe = plane.recipe();
    let rel = sub3(world, recipe.origin);
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    [
        dot3(rel, x) - center_cm[0],
        dot3(rel, y) - center_cm[1],
        dot3(rel, n),
    ]
}

pub(in crate::owner) fn ray_triangle_hit(
    origin: [f64; 3],
    dir: [f64; 3],
    tri: [[f64; 3]; 3],
) -> Option<f64> {
    let e1 = sub3(tri[1], tri[0]);
    let e2 = sub3(tri[2], tri[0]);
    let h = cross3(dir, e2);
    let a = dot3(e1, h);
    if a.abs() <= 1e-10 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub3(origin, tri[0]);
    let u = f * dot3(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross3(s, e1);
    let v = f * dot3(dir, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * dot3(e2, q);
    (t > 1e-6 && t.is_finite()).then_some(t)
}

pub(in crate::owner) fn push_axis_symmetry_plane<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    axis: usize,
    ext: f64,
    color: [f32; 4],
    to_world: &F,
) {
    let corners = match axis {
        0 => [
            [0.0, -ext, -ext],
            [0.0, ext, -ext],
            [0.0, ext, ext],
            [0.0, -ext, ext],
        ],
        1 => [
            [-ext, 0.0, -ext],
            [ext, 0.0, -ext],
            [ext, 0.0, ext],
            [-ext, 0.0, ext],
        ],
        _ => [
            [-ext, -ext, 0.0],
            [ext, -ext, 0.0],
            [ext, ext, 0.0],
            [-ext, ext, 0.0],
        ],
    };
    push_world_quad(out, corners.map(to_world), color);
}

pub(in crate::owner) fn push_tri(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    color: [f32; 4],
) {
    let n = normalize3(cross3(sub3(b, a), sub3(c, a)));
    let nf = [n[0] as f32, n[1] as f32, n[2] as f32];
    out.push(ViewportTriangle {
        positions: [
            [a[0] as f32, a[1] as f32, a[2] as f32],
            [b[0] as f32, b[1] as f32, b[2] as f32],
            [c[0] as f32, c[1] as f32, c[2] as f32],
        ],
        normals: Some([nf, nf, nf]),
        color,
        face_index: None,
    });
}

pub(in crate::owner) fn push_world_quad(
    out: &mut Vec<ViewportTriangle>,
    pts: [[f64; 3]; 4],
    color: [f32; 4],
) {
    let p = pts.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]);
    out.push(ViewportTriangle {
        positions: [p[0], p[1], p[2]],
        normals: None,
        color,
        face_index: None,
    });
    out.push(ViewportTriangle {
        positions: [p[0], p[2], p[3]],
        normals: None,
        color,
        face_index: None,
    });
}

pub(in crate::owner) fn local_to_world(
    plane: &SketchPlane,
    center_cm: [f64; 2],
    local: [f64; 3],
) -> [f64; 3] {
    let recipe = plane.recipe();
    let o = recipe.origin;
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    let lx = local[0] + center_cm[0];
    let ly = local[1] + center_cm[1];
    let lz = local[2];
    [
        o[0] + x[0] * lx + y[0] * ly + n[0] * lz,
        o[1] + x[1] * lx + y[1] * ly + n[1] * lz,
        o[2] + x[2] * lx + y[2] * ly + n[2] * lz,
    ]
}

impl_desktop_owner! {
    pub(in crate::owner) fn set_additive_freeform_preview(
        &mut self,
        document: u64,
        generation: u64,
        triangles: Vec<ViewportTriangle>,
    ) {
        let scene = ViewportScene {
            background: self.part_background(),
            triangles,
        };
        let kind = crate::owner::owner_extrusion_preview::PreviewKind::Additive;
        self.extrusion_preview = Some((document, generation, scene, kind));
        self.part_scenes.invalidate_presentation();
    }

    pub(in crate::owner) fn commit_freeform_primitive_or_create(
        &mut self,
        document: u64,
        append_label: &str,
        primitive: FreeformPrimitive,
        prepare: impl FnOnce(&DocumentSnapshot) -> Result<PreparedFreeform, String>,
    ) -> Result<FeatureId, String> {
        let active_form = self.active_freeform_for(document);
        match active_form {
            None => {
                let prepared = {
                    let session = self.workspace_session(document)?;
                    prepare(session.snapshot())?
                };
                let label = format!("Create {}", prepared.name());
                let id = self.commit_part_feature_edit(document, &label, |snapshot, ids| {
                    prepared.clone().create(snapshot, ids)
                })?;
                self.create_features.freeform.active_form = Some((document, id));
                Ok(id)
            }
            Some(existing_id) => {
                self.commit_part_feature_edit(document, append_label, |snapshot, _| {
                    append_freeform_primitive(snapshot, existing_id, primitive.clone()).map(|_| ())
                })?;
                Ok(existing_id)
            }
        }
    }

    pub(in crate::owner) fn resolve_origin_plane_pick(
        &self,
        active: bool,
        kind: GuiOriginPlaneKind,
    ) -> Result<Option<(u64, u64, WorkPlaneReference)>, String> {
        if !active {
            return Ok(None);
        }
        let document = self.active_document_id()?;
        let generation = self.workspace_session(document)?.generation();
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        Ok(Some((document, generation, WorkPlaneReference::Origin(origin))))
    }

    pub(in crate::owner) fn pick_center_on_freeform_plane(
        &self,
        document: u64,
        line: [[f64; 3]; 2],
        picked_plane: Option<&WorkPlaneReference>,
    ) -> Result<Option<([f64; 2], u64)>, String> {
        let Some(plane_ref) = picked_plane else {
            return Ok(None);
        };
        let plane = self.resolve_freeform_plane_ref(document, plane_ref)?;
        let Some(center_cm) = intersect_ray_with_plane(line, &plane) else {
            return Ok(None);
        };
        let generation = self.workspace_session(document)?.generation();
        Ok(Some((center_cm, generation)))
    }

    pub(in crate::owner) fn apply_additive_freeform_preview(
        &mut self,
        document: u64,
        generation: u64,
        validated: Result<(), String>,
        plane_ref: &WorkPlaneReference,
        build: impl FnOnce(&SketchPlane) -> Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        let result = validated.and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(document, plane_ref)?;
            let mut triangles = self.active_form_overlay_triangles(document)?;
            triangles.extend(build(&plane));
            self.set_additive_freeform_preview(document, generation, triangles);
            Ok(())
        });
        if result.is_err() {
            self.clear_extrusion_preview();
        }
        result
    }

    pub(in crate::owner) fn freeform_primitives_for(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<Option<(u64, Vec<FreeformPrimitive>)>, String> {
        let session = self.workspace_session(document)?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(None);
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(None);
        };
        Ok(Some((session.generation(), def.primitives().to_vec())))
    }

    pub(in crate::owner) fn active_freeform_box_spec(
        &self,
        document: u64,
    ) -> Result<Option<(FeatureId, FreeformBoxSpec)>, String> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let Some((_, primitives)) = self.freeform_primitives_for(document, form_id)? else {
            return Ok(None);
        };
        let box_spec = primitives.into_iter().find_map(|p| match p {
            FreeformPrimitive::Box(spec) => Some(spec),
            _ => None,
        });
        Ok(box_spec.map(|spec| (form_id, spec)))
    }

    pub(in crate::owner) fn freeform_control_faces(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<Vec<FreeformQuadFace>, String> {
        let Some((_, primitives)) = self.freeform_primitives_for(document, form_id)? else {
            return Ok(Vec::new());
        };
        let mut all_faces = Vec::new();
        for (prim_idx, primitive) in primitives.iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                all_faces.extend(extract_box_control_faces(prim_idx, &plane, spec));
            }
        }
        Ok(all_faces)
    }

    /// Convert the active (or latest) Freeform/SubD body into a real conformal NURBS
    /// `NonParametricBase` surface body using `freeform_to_subd_cage` + `subd_to_nurbs_patches`.
    pub(super) fn convert_active_freeform_to_nurbs(&mut self) -> Result<bool, String> {
        use oblikovati_model::{
            feature::{
                non_parametric_base::{NonParametricBaseDefinition, NonParametricBaseOutputType},
                surfacing_feature::freeform_to_subd_cage,
            },
            surfacing::subd::subd_to_nurbs_patches,
        };
        let document = self.active_document_id()?;
        let active_id = self.active_freeform_for(document);
        let (source_name, nurbs_name, base_def) = {
            let session = self.workspace_session(document)?;
            let snapshot = session.snapshot();
            let target = active_id
                .and_then(|id| snapshot.work_geometry.get(id).ok())
                .or_else(|| {
                    snapshot
                        .work_geometry
                        .features()
                        .iter()
                        .rev()
                        .find(|f| {
                            !f.suppressed()
                                && matches!(f.definition(), PartFeatureDefinition::Freeform(_))
                        })
                })
                .ok_or_else(|| {
                    "convert freeform to NURBS: no active or existing Freeform body".to_string()
                })?;
            let PartFeatureDefinition::Freeform(def) = target.definition() else {
                return Err(format!(
                    "convert freeform to NURBS: feature '{}' is not a Freeform body",
                    target.name()
                ));
            };
            let cage = freeform_to_subd_cage(snapshot, def)?;
            let conv = subd_to_nurbs_patches(&cage, 1).map_err(|e| e.to_string())?;
            let mut body = conv.brep_body;
            body.solid = false;
            let base_def =
                NonParametricBaseDefinition::new(body, NonParametricBaseOutputType::Surface)?;
            let src = target.name().to_string();
            let name = next_freeform_nurbs_name(snapshot, &src);
            (src, name, base_def)
        };

        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Convert Freeform to NURBS", |snapshot, ids| {
                snapshot
                    .create_non_parametric_base(&nurbs_name, base_def.clone(), ids)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))
            })
            .map_err(|cause| cause.to_string())?;

        if active_id.is_some() {
            self.create_features.freeform.active_form = None;
            self.create_features.freeform.faceted_display = false;
            self.create_features.freeform.translucent = false;
            self.create_features.freeform.select_through.0 = true;
            self.create_features.freeform.clear_all_drafts();
            self.clear_extrusion_preview();
        }
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!(
            "Converted '{source_name}' to conformal NURBS surface '{nurbs_name}'."
        ));
        Ok(true)
    }
}

fn next_freeform_nurbs_name(snapshot: &DocumentSnapshot, source_name: &str) -> String {
    let base = format!("{source_name} NURBS");
    let exists = |candidate: &str| {
        snapshot
            .work_geometry
            .features()
            .iter()
            .any(|f| f.name() == candidate)
    };
    if !exists(&base) {
        return base;
    }
    for i in 2usize.. {
        let candidate = format!("{source_name} NURBS{i}");
        if !exists(&candidate) {
            return candidate;
        }
    }
    "FreeformNurbs1".to_string()
}
