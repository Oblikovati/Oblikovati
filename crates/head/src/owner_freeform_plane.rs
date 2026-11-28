// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live planar preview, and commit for Part Freeform Plane (#3918).
use super::super::*;
use super::intersect_ray_with_plane;
use super::plane_mesh::build_freeform_plane_preview_triangles;
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_plane};
use oblikovati_gui::{
    GuiFreeformPlaneAction, GuiFreeformPlanePick, GuiFreeformPlanePickTarget,
    GuiFreeformPlanePreview, GuiFreeformPlanePreviewState, GuiFreeformPlaneRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformPlaneSpec, FreeformPrimitive},
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use oblikovati_viewport::ViewportScene;

pub(in crate::owner) struct FreeformPlanePreview {
    pub(super) request: GuiFreeformPlaneRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformPlaneOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiFreeformPlanePickTarget,
    pub(in crate::owner) picked_plane: Option<WorkPlaneReference>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformPlanePick>,
    pub(in crate::owner) preview: Option<FreeformPlanePreview>,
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
    pub(in crate::owner) fn gui_freeform_plane_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformPlanePreviewState> {
        let preview = self.create_features.freeform.plane.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformPlanePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformPlanePreview::Ready,
                    Err(cause) => GuiFreeformPlanePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_plane_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformPlanePick> {
        self.create_features
            .freeform
            .plane
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_plane_command(
        &mut self,
        action: GuiFreeformPlaneAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformPlaneAction::Open => {
                let plane = &mut self.create_features.freeform.plane;
                plane.active = true;
                plane.picked_plane = None;
                plane.pick_target = GuiFreeformPlanePickTarget::Plane;
                plane.preview = None;
                Ok(false)
            }
            GuiFreeformPlaneAction::SetPickTarget(target) => {
                self.create_features.freeform.plane.pick_target = target;
                Ok(false)
            }
            GuiFreeformPlaneAction::PickOriginPlane(kind) => {
                self.pick_freeform_plane_origin_plane(kind)
            }
            GuiFreeformPlaneAction::Preview(request) => self.preview_freeform_plane(&request),
            GuiFreeformPlaneAction::Commit(request) => self.commit_freeform_plane(&request),
            GuiFreeformPlaneAction::Clear => {
                let plane = &mut self.create_features.freeform.plane;
                plane.active = false;
                plane.picked_plane = None;
                plane.preview = None;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_plane_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.plane.active {
            return Ok(None);
        }
        let Some(plane_ref) = self.create_features.freeform.plane.picked_plane.clone() else {
            return Ok(Some(false));
        };
        let plane = self.resolve_freeform_plane_ref(document, &plane_ref)?;
        let Some(center_cm) = intersect_ray_with_plane(line, &plane) else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let state = &mut self.create_features.freeform.plane;
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformPlanePick {
            document,
            generation,
            sequence: state.pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    fn pick_freeform_plane_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.plane.active {
            return Ok(false);
        }
        let document = self.active_document_id()?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        let plane_ref = WorkPlaneReference::Origin(origin);
        let state = &mut self.create_features.freeform.plane;
        state.picked_plane = Some(plane_ref.clone());
        state.pick_target = GuiFreeformPlanePickTarget::Center;
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformPlanePick {
            document,
            generation,
            sequence: state.pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    fn preview_freeform_plane(
        &mut self,
        request: &GuiFreeformPlaneRequest,
    ) -> Result<bool, String> {
        let spec = request_to_plane_spec(request);
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            triangles.extend(build_freeform_plane_preview_triangles(&plane, &spec));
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
        self.create_features.freeform.plane.preview = Some(FreeformPlanePreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_plane(&mut self, request: &GuiFreeformPlaneRequest) -> Result<bool, String> {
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
                    "Add Freeform Plane",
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
        let state = &mut self.create_features.freeform.plane;
        state.active = false;
        state.picked_plane = None;
        state.preview = None;
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_plane_spec(req: &GuiFreeformPlaneRequest) -> FreeformPlaneSpec {
    FreeformPlaneSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        length_cm: req.length_cm,
        width_cm: req.width_cm,
        length_faces: req.length_faces,
        width_faces: req.width_faces,
        symmetry_length: req.symmetry_length,
        symmetry_width: req.symmetry_width,
    }
}
