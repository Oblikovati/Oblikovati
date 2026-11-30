// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live Catmull-Clark preview, and commit workflow for Freeform Torus (#3918).
use super::intersect_ray_with_plane;
use super::torus_mesh::build_freeform_torus_preview_triangles;
use crate::owner::*;
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_torus};
use oblikovati_gui::{
    GuiFreeformBoxPickTarget, GuiFreeformTorusAction, GuiFreeformTorusPick,
    GuiFreeformTorusPreview, GuiFreeformTorusPreviewState, GuiFreeformTorusRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformPrimitive, FreeformTorusSpec},
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use oblikovati_viewport::ViewportScene;

pub(in crate::owner) struct FreeformTorusPreview {
    pub(super) request: GuiFreeformTorusRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformTorusOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiFreeformBoxPickTarget,
    pub(in crate::owner) picked_plane: Option<WorkPlaneReference>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformTorusPick>,
    pub(in crate::owner) preview: Option<FreeformTorusPreview>,
}

impl FreeformTorusOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.picked_plane = None;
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
    pub(in crate::owner) fn gui_freeform_torus_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformTorusPreviewState> {
        let preview = self.create_features.freeform.torus.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformTorusPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformTorusPreview::Ready,
                    Err(cause) => GuiFreeformTorusPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_torus_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformTorusPick> {
        self.create_features
            .freeform
            .torus
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_torus_command(
        &mut self,
        action: GuiFreeformTorusAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformTorusAction::Open => {
                self.create_features.freeform.torus.active = true;
                self.create_features.freeform.torus.picked_plane = None;
                self.create_features.freeform.torus.pick_target = GuiFreeformBoxPickTarget::Plane;
                self.create_features.freeform.torus.preview = None;
                Ok(false)
            }
            GuiFreeformTorusAction::SetPickTarget(target) => {
                self.create_features.freeform.torus.pick_target = target;
                Ok(false)
            }
            GuiFreeformTorusAction::PickOriginPlane(kind) => {
                self.pick_freeform_torus_origin_plane(kind)
            }
            GuiFreeformTorusAction::Preview(request) => self.preview_freeform_torus(&request),
            GuiFreeformTorusAction::Commit(request) => self.commit_freeform_torus(&request),
            GuiFreeformTorusAction::Clear => {
                self.create_features.freeform.torus.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_torus_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.torus.active {
            return Ok(None);
        }
        let Some(plane_ref) = self.create_features.freeform.torus.picked_plane.clone() else {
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
        self.create_features.freeform.torus.pick_seq += 1;
        self.create_features.freeform.torus.pick = Some(GuiFreeformTorusPick {
            document,
            generation,
            sequence: self.create_features.freeform.torus.pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    fn pick_freeform_torus_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.torus.active {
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
        self.create_features.freeform.torus.picked_plane = Some(plane_ref.clone());
        self.create_features.freeform.torus.pick_target = GuiFreeformBoxPickTarget::Center;
        self.create_features.freeform.torus.pick_seq += 1;
        self.create_features.freeform.torus.pick = Some(GuiFreeformTorusPick {
            document,
            generation,
            sequence: self.create_features.freeform.torus.pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    fn preview_freeform_torus(
        &mut self,
        request: &GuiFreeformTorusRequest,
    ) -> Result<bool, String> {
        let spec = request_to_torus_spec(request);
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            triangles.extend(build_freeform_torus_preview_triangles(&plane, &spec));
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
        self.create_features.freeform.torus.preview = Some(FreeformTorusPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_torus(&mut self, request: &GuiFreeformTorusRequest) -> Result<bool, String> {
        let spec = request_to_torus_spec(request);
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
                    prepare_freeform_torus(session.snapshot(), spec, false)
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
                    "Add Freeform Torus",
                    |snapshot, _| {
                        append_freeform_primitive(
                            snapshot,
                            existing_id,
                            FreeformPrimitive::Torus(spec.clone()),
                        )
                        .map(|_| ())
                    },
                )
                .map_err(|cause| cause.to_string())?;
                existing_id
            }
        };
        self.create_features.freeform.torus.clear_draft();
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_torus_spec(req: &GuiFreeformTorusRequest) -> FreeformTorusSpec {
    FreeformTorusSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        radius_cm: req.radius_cm,
        ring_cm: req.ring_cm,
        radius_faces: req.radius_faces,
        ring_faces: req.ring_faces,
        symmetry_x: req.symmetry_x,
        symmetry_y: req.symmetry_y,
        symmetry_z: req.symmetry_z,
    }
}
