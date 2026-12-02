// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, preview, and commit handlers for Freeform Sphere (#3918).
use super::sphere_mesh::build_freeform_sphere_preview_triangles;
use oblikovati_automation::prepare_freeform_sphere;
use oblikovati_gui::{
    GuiFreeformSphereAction, GuiFreeformSpherePick, GuiFreeformSpherePickTarget,
    GuiFreeformSpherePreview, GuiFreeformSpherePreviewState, GuiFreeformSphereRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformPrimitive, FreeformSphereSpec},
    work_plane::WorkPlaneReference,
};

pub(in crate::owner) struct FreeformSpherePreview {
    pub(super) request: GuiFreeformSphereRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformSphereOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiFreeformSpherePickTarget,
    pub(in crate::owner) picked_plane: Option<WorkPlaneReference>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformSpherePick>,
    pub(in crate::owner) preview: Option<FreeformSpherePreview>,
}

impl FreeformSphereOwnerState {
    pub(super) fn clear(&mut self) {
        self.active = false;
        self.picked_plane = None;
        self.preview = None;
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_freeform_sphere_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformSpherePreviewState> {
        let preview = self.create_features.freeform.sphere.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformSpherePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformSpherePreview::Ready,
                    Err(cause) => GuiFreeformSpherePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_sphere_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformSpherePick> {
        self.create_features
            .freeform
            .sphere
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_sphere_command(
        &mut self,
        action: GuiFreeformSphereAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformSphereAction::Open => {
                self.create_features.freeform.sphere.active = true;
                self.create_features.freeform.sphere.picked_plane = None;
                self.create_features.freeform.sphere.pick_target =
                    GuiFreeformSpherePickTarget::Plane;
                self.create_features.freeform.sphere.preview = None;
                Ok(false)
            }
            GuiFreeformSphereAction::SetPickTarget(target) => {
                self.create_features.freeform.sphere.pick_target = target;
                Ok(false)
            }
            GuiFreeformSphereAction::PickOriginPlane(kind) => {
                self.pick_freeform_sphere_origin_plane(kind)
            }
            GuiFreeformSphereAction::Preview(request) => self.preview_freeform_sphere(&request),
            GuiFreeformSphereAction::Commit(request) => self.commit_freeform_sphere(&request),
            GuiFreeformSphereAction::Clear => {
                self.create_features.freeform.sphere.clear();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_sphere_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.sphere.active {
            return Ok(None);
        }
        let plane_ref = self.create_features.freeform.sphere.picked_plane.clone();
        let Some((center_cm, generation)) =
            self.pick_center_on_freeform_plane(document, line, plane_ref.as_ref())?
        else {
            return Ok(Some(false));
        };
        self.create_features.freeform.sphere.pick_seq += 1;
        self.create_features.freeform.sphere.pick = Some(GuiFreeformSpherePick {
            document,
            generation,
            sequence: self.create_features.freeform.sphere.pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    fn pick_freeform_sphere_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        let Some((document, generation, plane_ref)) =
            self.resolve_origin_plane_pick(self.create_features.freeform.sphere.active, kind)?
        else {
            return Ok(false);
        };
        self.create_features.freeform.sphere.picked_plane = Some(plane_ref.clone());
        self.create_features.freeform.sphere.pick_target = GuiFreeformSpherePickTarget::Center;
        self.create_features.freeform.sphere.pick_seq += 1;
        self.create_features.freeform.sphere.pick = Some(GuiFreeformSpherePick {
            document,
            generation,
            sequence: self.create_features.freeform.sphere.pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    fn preview_freeform_sphere(
        &mut self,
        request: &GuiFreeformSphereRequest,
    ) -> Result<bool, String> {
        let spec = request_to_sphere_spec(request);
        let result = self.apply_additive_freeform_preview(
            request.document,
            request.generation,
            spec.validate(),
            &spec.plane,
            |plane| build_freeform_sphere_preview_triangles(plane, &spec),
        );
        self.create_features.freeform.sphere.preview = Some(FreeformSpherePreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_sphere(
        &mut self,
        request: &GuiFreeformSphereRequest,
    ) -> Result<bool, String> {
        let spec = request_to_sphere_spec(request);
        spec.validate()?;
        let document = request.document;
        let form_id = self.commit_freeform_primitive_or_create(
            document,
            "Add Freeform Sphere",
            FreeformPrimitive::Sphere(spec.clone()),
            |snapshot| prepare_freeform_sphere(snapshot, spec, false).map_err(|cause| cause.to_string()),
        )?;
        self.create_features.freeform.sphere.clear();
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_sphere_spec(req: &GuiFreeformSphereRequest) -> FreeformSphereSpec {
    FreeformSphereSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        radius_cm: req.radius_cm,
        longitude: req.longitude,
        latitude: req.latitude,
        symmetry_x: req.symmetry_x,
        symmetry_y: req.symmetry_y,
        symmetry_z: req.symmetry_z,
    }
}
