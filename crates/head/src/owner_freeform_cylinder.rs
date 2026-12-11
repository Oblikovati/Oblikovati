// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner picking, live preview, and commit workflow for Part Freeform Cylinder (#3918).
use super::cylinder_mesh::build_freeform_cylinder_preview_triangles;
use crate::runtime::gui_dto_bridge::FromGui;
use oblikovati_automation::prepare_freeform_cylinder;
use oblikovati_gui::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget,
    GuiFreeformCylinderPreview, GuiFreeformCylinderPreviewState, GuiFreeformCylinderRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::freeform::{FreeformCylinderSpec, FreeformPrimitive};

pub(in crate::owner) struct FreeformCylinderPreview {
    pub(super) request: GuiFreeformCylinderRequest,
    result: Result<(), String>,
}

impl_desktop_owner! {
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
        let plane_ref = self.create_features.freeform.cylinder_picked_plane.clone();
        let Some((center_cm, generation)) =
            self.pick_center_on_freeform_plane(document, line, plane_ref.as_ref())?
        else {
            return Ok(Some(false));
        };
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
        let Some((document, generation, plane_ref)) =
            self.resolve_origin_plane_pick(self.create_features.freeform.cylinder_active, kind)?
        else {
            return Ok(false);
        };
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
        let result = self.apply_additive_freeform_preview(
            request.document,
            request.generation,
            spec.validate(),
            &spec.plane,
            |plane| build_freeform_cylinder_preview_triangles(plane, &spec),
        );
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
        let form_id = self.commit_freeform_primitive_or_create(
            document,
            "Add Freeform Cylinder",
            FreeformPrimitive::Cylinder(spec.clone()),
            |snapshot| prepare_freeform_cylinder(snapshot, spec, false).map_err(|cause| cause.to_string()),
        )?;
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
        direction: req.direction.from_gui(),
        capped: req.capped,
        symmetry_x: req.symmetry_x,
        symmetry_y: req.symmetry_y,
        symmetry_z: req.symmetry_z,
    }
}
