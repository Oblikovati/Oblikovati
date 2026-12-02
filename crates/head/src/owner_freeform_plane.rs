// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live planar preview, and commit for Part Freeform Plane (#3918).
use super::plane_mesh::build_freeform_plane_preview_triangles;
use oblikovati_automation::prepare_freeform_plane;
use oblikovati_gui::{
    GuiFreeformPlaneAction, GuiFreeformPlanePick, GuiFreeformPlanePickTarget,
    GuiFreeformPlanePreview, GuiFreeformPlanePreviewState, GuiFreeformPlaneRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformPlaneSpec, FreeformPrimitive},
    work_plane::WorkPlaneReference,
};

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

impl_desktop_owner! {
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
        let plane_ref = self.create_features.freeform.plane.picked_plane.clone();
        let Some((center_cm, generation)) =
            self.pick_center_on_freeform_plane(document, line, plane_ref.as_ref())?
        else {
            return Ok(Some(false));
        };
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
        let Some((document, generation, plane_ref)) =
            self.resolve_origin_plane_pick(self.create_features.freeform.plane.active, kind)?
        else {
            return Ok(false);
        };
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
        let result = self.apply_additive_freeform_preview(
            request.document,
            request.generation,
            spec.validate(),
            &spec.plane,
            |plane| build_freeform_plane_preview_triangles(plane, &spec),
        );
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
        let form_id = self.commit_freeform_primitive_or_create(
            document,
            "Add Freeform Plane",
            FreeformPrimitive::Plane(spec.clone()),
            |snapshot| prepare_freeform_plane(snapshot, spec, false).map_err(|cause| cause.to_string()),
        )?;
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
