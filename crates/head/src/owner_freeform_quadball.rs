// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live Quadball preview, and commit workflow (#3918).
use super::quadball_mesh::build_freeform_quadball_preview_triangles;
use oblikovati_automation::prepare_freeform_quadball;
use oblikovati_gui::{
    GuiFreeformQuadballAction, GuiFreeformQuadballPick, GuiFreeformQuadballPickTarget,
    GuiFreeformQuadballPreview, GuiFreeformQuadballPreviewState, GuiFreeformQuadballRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::freeform::{FreeformPrimitive, FreeformQuadballSpec};

pub(in crate::owner) struct FreeformQuadballPreview {
    pub(super) request: GuiFreeformQuadballRequest,
    result: Result<(), String>,
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_freeform_quadball_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformQuadballPreviewState> {
        let preview = self.create_features.freeform.quadball_preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformQuadballPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformQuadballPreview::Ready,
                    Err(cause) => GuiFreeformQuadballPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_quadball_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformQuadballPick> {
        self.create_features
            .freeform
            .quadball_pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_quadball_command(
        &mut self,
        action: GuiFreeformQuadballAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformQuadballAction::Open => {
                self.create_features.freeform.quadball_active = true;
                self.create_features.freeform.quadball_picked_plane = None;
                self.create_features.freeform.quadball_pick_target =
                    GuiFreeformQuadballPickTarget::Plane;
                self.create_features.freeform.quadball_preview = None;
                Ok(false)
            }
            GuiFreeformQuadballAction::SetPickTarget(target) => {
                self.create_features.freeform.quadball_pick_target = target;
                Ok(false)
            }
            GuiFreeformQuadballAction::PickOriginPlane(kind) => {
                self.pick_freeform_quadball_origin_plane(kind)
            }
            GuiFreeformQuadballAction::Preview(request) => self.preview_freeform_quadball(&request),
            GuiFreeformQuadballAction::Commit(request) => self.commit_freeform_quadball(&request),
            GuiFreeformQuadballAction::Clear => {
                self.create_features.freeform.quadball_active = false;
                self.create_features.freeform.quadball_picked_plane = None;
                self.create_features.freeform.quadball_preview = None;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_quadball_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.quadball_active {
            return Ok(None);
        }
        let plane_ref = self.create_features.freeform.quadball_picked_plane.clone();
        let Some((center_cm, generation)) =
            self.pick_center_on_freeform_plane(document, line, plane_ref.as_ref())?
        else {
            return Ok(Some(false));
        };
        self.create_features.freeform.quadball_pick_seq += 1;
        self.create_features.freeform.quadball_pick = Some(GuiFreeformQuadballPick {
            document,
            generation,
            sequence: self.create_features.freeform.quadball_pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    fn pick_freeform_quadball_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        let Some((document, generation, plane_ref)) =
            self.resolve_origin_plane_pick(self.create_features.freeform.quadball_active, kind)?
        else {
            return Ok(false);
        };
        self.create_features.freeform.quadball_picked_plane = Some(plane_ref.clone());
        self.create_features.freeform.quadball_pick_target = GuiFreeformQuadballPickTarget::Center;
        self.create_features.freeform.quadball_pick_seq += 1;
        self.create_features.freeform.quadball_pick = Some(GuiFreeformQuadballPick {
            document,
            generation,
            sequence: self.create_features.freeform.quadball_pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    fn preview_freeform_quadball(
        &mut self,
        request: &GuiFreeformQuadballRequest,
    ) -> Result<bool, String> {
        let spec = request_to_quadball_spec(request);
        let result = self.apply_additive_freeform_preview(
            request.document,
            request.generation,
            spec.validate(),
            &spec.plane,
            |plane| build_freeform_quadball_preview_triangles(plane, &spec),
        );
        self.create_features.freeform.quadball_preview = Some(FreeformQuadballPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_quadball(
        &mut self,
        request: &GuiFreeformQuadballRequest,
    ) -> Result<bool, String> {
        let spec = request_to_quadball_spec(request);
        spec.validate()?;
        let document = request.document;
        let form_id = self.commit_freeform_primitive_or_create(
            document,
            "Add Freeform Quadball",
            FreeformPrimitive::Quadball(spec.clone()),
            |snapshot| prepare_freeform_quadball(snapshot, spec, false).map_err(|cause| cause.to_string()),
        )?;
        self.create_features.freeform.quadball_active = false;
        self.create_features.freeform.quadball_picked_plane = None;
        self.create_features.freeform.quadball_preview = None;
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_quadball_spec(req: &GuiFreeformQuadballRequest) -> FreeformQuadballSpec {
    FreeformQuadballSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        radius_cm: req.radius_cm,
        faces: req.faces,
        symmetry_x: req.symmetry_x,
        symmetry_y: req.symmetry_y,
        symmetry_z: req.symmetry_z,
    }
}
