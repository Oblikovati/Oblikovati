// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner picking, live preview, and commit workflow for Part Freeform Cylinder (#3918).
use super::super::*;
use super::cylinder_mesh::build_freeform_cylinder_preview_triangles;
use super::mesh::intersect_ray_with_plane;
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_cylinder};
use oblikovati_gui::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget,
    GuiFreeformCylinderPreview, GuiFreeformCylinderPreviewState, GuiFreeformCylinderRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformCylinderSpec, FreeformPrimitive},
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use oblikovati_viewport::ViewportScene;

pub(in crate::owner) struct FreeformCylinderPreview {
    pub(super) request: GuiFreeformCylinderRequest,
    result: Result<(), String>,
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
    pub(in crate::owner) fn gui_freeform_cylinder_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformCylinderPreviewState> {
        let preview = self.create_features.freeform.cylinder_preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformCylinderPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformCylinderPreview::Ready,
                    Err(cause) => GuiFreeformCylinderPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_cylinder_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformCylinderPick> {
        self.create_features
            .freeform
            .cylinder_pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_cylinder_command(
        &mut self,
        action: GuiFreeformCylinderAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformCylinderAction::Open => {
                self.create_features.freeform.cylinder_active = true;
                self.create_features.freeform.cylinder_picked_plane = None;
                self.create_features.freeform.cylinder_pick_target =
                    GuiFreeformCylinderPickTarget::Plane;
                self.create_features.freeform.cylinder_preview = None;
                Ok(false)
            }
            GuiFreeformCylinderAction::SetPickTarget(target) => {
                self.create_features.freeform.cylinder_pick_target = target;
                Ok(false)
            }
            GuiFreeformCylinderAction::PickOriginPlane(kind) => {
                self.pick_freeform_cylinder_origin_plane(kind)
            }
            GuiFreeformCylinderAction::Preview(request) => self.preview_freeform_cylinder(&request),
            GuiFreeformCylinderAction::Commit(request) => self.commit_freeform_cylinder(&request),
            GuiFreeformCylinderAction::Clear => {
                self.create_features.freeform.cylinder_active = false;
                self.create_features.freeform.cylinder_picked_plane = None;
                self.create_features.freeform.cylinder_preview = None;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_cylinder_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.cylinder_active {
            return Ok(None);
        }
        let Some(plane_ref) = self.create_features.freeform.cylinder_picked_plane.clone() else {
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
        self.create_features.freeform.cylinder_pick_seq += 1;
        self.create_features.freeform.cylinder_pick = Some(GuiFreeformCylinderPick {
            document,
            generation,
            sequence: self.create_features.freeform.cylinder_pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    fn pick_freeform_cylinder_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.cylinder_active {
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
        self.create_features.freeform.cylinder_picked_plane = Some(plane_ref.clone());
        self.create_features.freeform.cylinder_pick_target = GuiFreeformCylinderPickTarget::Center;
        self.create_features.freeform.cylinder_pick_seq += 1;
        self.create_features.freeform.cylinder_pick = Some(GuiFreeformCylinderPick {
            document,
            generation,
            sequence: self.create_features.freeform.cylinder_pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    fn preview_freeform_cylinder(
        &mut self,
        request: &GuiFreeformCylinderRequest,
    ) -> Result<bool, String> {
        let spec = request_to_cylinder_spec(request);
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            triangles.extend(build_freeform_cylinder_preview_triangles(&plane, &spec));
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
        self.create_features.freeform.cylinder_preview = Some(FreeformCylinderPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_cylinder(
        &mut self,
        request: &GuiFreeformCylinderRequest,
    ) -> Result<bool, String> {
        let spec = request_to_cylinder_spec(request);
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
                    prepare_freeform_cylinder(session.snapshot(), spec, false)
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
                    "Add Freeform Cylinder",
                    |snapshot, _| {
                        append_freeform_primitive(
                            snapshot,
                            existing_id,
                            FreeformPrimitive::Cylinder(spec.clone()),
                        )
                        .map(|_| ())
                    },
                )
                .map_err(|cause| cause.to_string())?;
                existing_id
            }
        };
        self.create_features.freeform.cylinder_active = false;
        self.create_features.freeform.cylinder_picked_plane = None;
        self.create_features.freeform.cylinder_preview = None;
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_cylinder_spec(req: &GuiFreeformCylinderRequest) -> FreeformCylinderSpec {
    FreeformCylinderSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        radius_cm: req.radius_cm,
        height_cm: req.height_cm,
        diameter_faces: req.diameter_faces,
        height_faces: req.height_faces,
        direction: req.direction,
        capped: req.capped,
        symmetry_x: req.symmetry_x,
        symmetry_y: req.symmetry_y,
        symmetry_z: req.symmetry_z,
    }
}
