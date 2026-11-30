// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, planar face picking, live subdivided preview, and commit for Freeform Convert (#3918).
use super::super::*;
use super::plane_mesh::build_freeform_plane_preview_triangles;
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_plane};
use oblikovati_gui::{
    GuiFreeformConvertAction, GuiFreeformConvertPick, GuiFreeformConvertPreview,
    GuiFreeformConvertPreviewState, GuiFreeformConvertRequest, GuiFreeformConvertSpacing,
};
use oblikovati_model::feature::{
    freeform::{FreeformPlaneSpec, FreeformPrimitive},
    work_plane::{WorkPlaneFaceReference, WorkPlaneReference},
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};

pub(in crate::owner) struct FreeformConvertPreview {
    pub(super) request: GuiFreeformConvertRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformConvertOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformConvertPick>,
    pub(in crate::owner) preview: Option<FreeformConvertPreview>,
}

impl FreeformConvertOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.preview = None;
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_freeform_convert_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformConvertPreviewState> {
        let preview = self.create_features.freeform.convert.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformConvertPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformConvertPreview::Ready,
                    Err(cause) => GuiFreeformConvertPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_convert_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformConvertPick> {
        self.create_features
            .freeform
            .convert
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(super) fn freeform_convert_command(
        &mut self,
        action: GuiFreeformConvertAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformConvertAction::Open => {
                let state = &mut self.create_features.freeform.convert;
                state.active = true;
                state.preview = None;
                Ok(false)
            }
            GuiFreeformConvertAction::Preview(request) => self.preview_freeform_convert(&request),
            GuiFreeformConvertAction::Commit(request) => self.commit_freeform_convert(&request),
            GuiFreeformConvertAction::Clear => {
                self.create_features.freeform.convert.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_convert_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.convert.active {
            return Ok(None);
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) = candidates.resolve_hit(
            &allowed,
            &self.ambient_selection,
            depth_window.unwrap_or(0.0),
        ) else {
            return Ok(Some(false));
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(Some(false));
        };
        let Some((center_cm, length_cm, width_cm)) =
            self.measure_planar_face_bounds(document, &key)?
        else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let face_ref = WorkPlaneReference::Face(WorkPlaneFaceReference::new(key)?);
        let state = &mut self.create_features.freeform.convert;
        state.pick_seq = state.pick_seq.saturating_add(1);
        state.pick = Some(GuiFreeformConvertPick {
            document,
            generation,
            sequence: state.pick_seq,
            face: face_ref,
            label: "Face 1".to_string(),
            center_cm,
            length_cm,
            width_cm,
        });
        Ok(Some(true))
    }

    fn measure_planar_face_bounds(
        &self,
        document: u64,
        face_key: &[u8],
    ) -> Result<Option<([f64; 2], f64, f64)>, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.part_scenes.current(session)?;
        for body in evaluation.ordered_bodies() {
            let Ok(plane) = body.face_plane(session.history(), guid, face_key) else {
                continue;
            };
            let recipe = plane.recipe();
            let origin = recipe.origin;
            let x_axis = recipe.x_axis;
            let y_axis = recipe.y_axis;
            let normal = plane.normal();
            let vertices = body
                .vertex_positions(session.history(), guid)
                .unwrap_or_default();
            let mut min_u = f64::INFINITY;
            let mut max_u = f64::NEG_INFINITY;
            let mut min_v = f64::INFINITY;
            let mut max_v = f64::NEG_INFINITY;
            for pt in vertices {
                let d = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
                let w = dot3(d, normal);
                if w.abs() < 1.0e-3 {
                    let u = dot3(d, x_axis);
                    let v = dot3(d, y_axis);
                    min_u = min_u.min(u);
                    max_u = max_u.max(u);
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                }
            }
            if min_u.is_finite() && min_v.is_finite() {
                let center_cm = [(min_u + max_u) * 0.5, (min_v + max_v) * 0.5];
                let length_cm = (max_u - min_u).abs().max(0.5);
                let width_cm = (max_v - min_v).abs().max(0.5);
                return Ok(Some((center_cm, length_cm, width_cm)));
            }
            return Ok(Some(([0.0, 0.0], 2.0, 2.0)));
        }
        Ok(None)
    }

    fn preview_freeform_convert(
        &mut self,
        request: &GuiFreeformConvertRequest,
    ) -> Result<bool, String> {
        let spec = request_to_plane_spec(request);
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            let mut sheet = build_freeform_plane_preview_triangles(&plane, &spec);
            lift_triangles(&mut sheet, plane.normal(), 0.008);
            triangles.extend(sheet);
            let scene = ViewportScene {
                background: self.part_background(),
                triangles,
            };
            let kind = super::super::super::owner_extrusion_preview::PreviewKind::Additive;
            self.extrusion_preview = Some((request.document, request.generation, scene, kind));
            self.part_scenes.invalidate_presentation();
            Ok(())
        });
        if result.is_err() {
            self.clear_extrusion_preview();
        }
        self.create_features.freeform.convert.preview = Some(FreeformConvertPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_convert(
        &mut self,
        request: &GuiFreeformConvertRequest,
    ) -> Result<bool, String> {
        let spec = request_to_plane_spec(request);
        spec.validate()?;
        let document = request.document;
        let active_form = self.active_freeform_for(document);
        let form_id = match active_form {
            None => {
                let prepared = {
                    let session = self
                        .files
                        .workspace()
                        .session(document)
                        .map_err(|cause| cause.to_string())?;
                    prepare_freeform_plane(session.snapshot(), spec, false)
                        .map_err(|cause| cause.to_string())?
                };
                let label = format!("Create {}", prepared.name());
                let (id, _) = oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    &label,
                    |snapshot, ids| prepared.clone().create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
                self.create_features.freeform.active_form = Some((document, id));
                id
            }
            Some(existing_id) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Convert to Freeform",
                    |snapshot, _| {
                        append_freeform_primitive(
                            snapshot,
                            existing_id,
                            FreeformPrimitive::Plane(spec.clone()),
                        )
                        .map(|_| ())
                    },
                )
                .map_err(|cause| cause.to_string())?;
                existing_id
            }
        };
        self.create_features.freeform.convert.clear_draft();
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_plane_spec(req: &GuiFreeformConvertRequest) -> FreeformPlaneSpec {
    let length_faces = match req.length_spacing {
        GuiFreeformConvertSpacing::Uniform => req.length_faces,
        GuiFreeformConvertSpacing::Curvature => {
            curvature_faces(req.length_cm, req.length_deviation_mm)
        }
    };
    let width_faces = match req.width_spacing {
        GuiFreeformConvertSpacing::Uniform => req.width_faces,
        GuiFreeformConvertSpacing::Curvature => {
            curvature_faces(req.width_cm, req.width_deviation_mm)
        }
    };
    FreeformPlaneSpec {
        plane: req.face.clone(),
        center_cm: req.center_cm,
        length_cm: req.length_cm,
        width_cm: req.width_cm,
        length_faces,
        width_faces,
        symmetry_length: false,
        symmetry_width: false,
    }
}

fn curvature_faces(span_cm: f64, deviation_mm: f64) -> u32 {
    let span_mm = (span_cm * 10.0).max(1.0);
    let dev = deviation_mm.max(0.05);
    ((span_mm / (dev * 10.0)).round() as u32).clamp(2, 16)
}

pub(super) fn lift_triangles(tris: &mut [ViewportTriangle], normal: [f64; 3], lift: f32) {
    let off = [
        normal[0] as f32 * lift,
        normal[1] as f32 * lift,
        normal[2] as f32 * lift,
    ];
    for tri in tris {
        for p in &mut tri.positions {
            p[0] += off[0];
            p[1] += off[1];
            p[2] += off[2];
        }
    }
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
