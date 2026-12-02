// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live Catmull-Clark preview, and commit workflow for Freeform Torus (#3918).
use super::torus_mesh::build_freeform_torus_preview_triangles;
use oblikovati_automation::prepare_freeform_torus;
use oblikovati_gui::{
    GuiFreeformBoxPickTarget, GuiFreeformTorusAction, GuiFreeformTorusPick,
    GuiFreeformTorusPreview, GuiFreeformTorusPreviewState, GuiFreeformTorusRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformPrimitive, FreeformTorusSpec},
    work_plane::WorkPlaneReference,
};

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

impl_desktop_owner! {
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
        let plane_ref = self.create_features.freeform.torus.picked_plane.clone();
        let Some((center_cm, generation)) =
            self.pick_center_on_freeform_plane(document, line, plane_ref.as_ref())?
        else {
            return Ok(Some(false));
        };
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
        let Some((document, generation, plane_ref)) =
            self.resolve_origin_plane_pick(self.create_features.freeform.torus.active, kind)?
        else {
            return Ok(false);
        };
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
        let result = self.apply_additive_freeform_preview(
            request.document,
            request.generation,
            spec.validate(),
            &spec.plane,
            |plane| build_freeform_torus_preview_triangles(plane, &spec),
        );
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
        let form_id = self.commit_freeform_primitive_or_create(
            document,
            "Add Freeform Torus",
            FreeformPrimitive::Torus(spec.clone()),
            |snapshot| prepare_freeform_torus(snapshot, spec, false).map_err(|cause| cause.to_string()),
        )?;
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
