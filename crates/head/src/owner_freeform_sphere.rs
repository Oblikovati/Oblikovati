// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, preview, and commit handlers for Freeform Sphere (#3918).
use super::super::*;
use super::intersect_ray_with_plane;
use super::sphere_mesh::build_freeform_sphere_preview_triangles;
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_sphere};
use oblikovati_gui::{
    GuiFreeformSphereAction, GuiFreeformSpherePick, GuiFreeformSpherePickTarget,
    GuiFreeformSpherePreview, GuiFreeformSpherePreviewState, GuiFreeformSphereRequest,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::{FreeformPrimitive, FreeformSphereSpec},
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use oblikovati_viewport::ViewportScene;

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

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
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
        let Some(plane_ref) = self.create_features.freeform.sphere.picked_plane.clone() else {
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
        if !self.create_features.freeform.sphere.active {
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
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            triangles.extend(build_freeform_sphere_preview_triangles(&plane, &spec));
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
        let active_form = self.active_freeform_for(document);
        let form_id = match active_form {
            None => {
                let prepared = {
                    let session = self
                        .files
                        .workspace()
                        .session(document)
                        .map_err(|cause| cause.to_string())?;
                    prepare_freeform_sphere(session.snapshot(), spec, false)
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
                    "Add Freeform Sphere",
                    |snapshot, _| {
                        append_freeform_primitive(
                            snapshot,
                            existing_id,
                            FreeformPrimitive::Sphere(spec.clone()),
                        )
                        .map(|_| ())
                    },
                )
                .map_err(|cause| cause.to_string())?;
                existing_id
            }
        };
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
