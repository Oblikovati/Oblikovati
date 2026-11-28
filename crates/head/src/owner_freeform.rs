// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live Catmull-Clark preview, and Freeform environment lifecycle (#3918).
use super::*;
#[path = "owner_freeform_cylinder.rs"]
pub(super) mod cylinder;
#[path = "owner_freeform_cylinder_mesh.rs"]
pub(super) mod cylinder_mesh;
#[path = "owner_freeform_mesh.rs"]
pub(super) mod mesh;
#[path = "owner_freeform_sphere.rs"]
pub(super) mod sphere;
#[path = "owner_freeform_sphere_mesh.rs"]
pub(super) mod sphere_mesh;
#[path = "owner_freeform_torus.rs"]
mod torus;
#[path = "owner_freeform_torus_mesh.rs"]
pub(super) mod torus_mesh;
#[path = "owner_freeform_quadball.rs"]
pub(super) mod quadball;
#[path = "owner_freeform_quadball_mesh.rs"]
pub(super) mod quadball_mesh;
use cylinder::FreeformCylinderPreview;
use cylinder_mesh::build_freeform_cylinder_preview_triangles;
use mesh::{build_freeform_box_preview_triangles, intersect_ray_with_plane};
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_box, replace_freeform};
use oblikovati_gui::{
    GuiFreeformAction, GuiFreeformBoxAction, GuiFreeformBoxPick, GuiFreeformBoxPickTarget,
    GuiFreeformBoxPreview, GuiFreeformBoxPreviewState, GuiFreeformBoxRequest,
    GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget, GuiFreeformQuadballPick,
    GuiFreeformQuadballPickTarget, GuiOriginPlaneKind,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        freeform::{FreeformBoxSpec, FreeformPrimitive},
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
    sketch::SketchPlane,
};
use oblikovati_viewport::ViewportScene;
use quadball_mesh::build_freeform_quadball_preview_triangles;
use sphere_mesh::build_freeform_sphere_preview_triangles;
use std::collections::BTreeSet;
use torus_mesh::build_freeform_torus_preview_triangles;

pub(in crate::owner) struct FreeformBoxPreview {
    pub(super) request: GuiFreeformBoxRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformOwnerState {
    pub(in crate::owner) active_form: Option<(u64, FeatureId)>,
    pub(in crate::owner) box_active: bool,
    pub(in crate::owner) pick_target: GuiFreeformBoxPickTarget,
    pub(in crate::owner) picked_plane: Option<WorkPlaneReference>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformBoxPick>,
    pub(in crate::owner) preview: Option<FreeformBoxPreview>,
    pub(in crate::owner) sphere: sphere::FreeformSphereOwnerState,
    pub(in crate::owner) cylinder_active: bool,
    pub(in crate::owner) cylinder_pick_target: GuiFreeformCylinderPickTarget,
    pub(in crate::owner) cylinder_picked_plane: Option<WorkPlaneReference>,
    pub(in crate::owner) cylinder_pick_seq: u64,
    pub(in crate::owner) cylinder_pick: Option<GuiFreeformCylinderPick>,
    pub(in crate::owner) cylinder_preview: Option<FreeformCylinderPreview>,
    pub(in crate::owner) torus: torus::FreeformTorusOwnerState,
    pub(in crate::owner) quadball_active: bool,
    pub(in crate::owner) quadball_pick_target: GuiFreeformQuadballPickTarget,
    pub(in crate::owner) quadball_picked_plane: Option<WorkPlaneReference>,
    pub(in crate::owner) quadball_pick_seq: u64,
    pub(in crate::owner) quadball_pick: Option<GuiFreeformQuadballPick>,
    pub(in crate::owner) quadball_preview: Option<quadball::FreeformQuadballPreview>,
}

impl FreeformOwnerState {
    pub(super) fn clear_all_drafts(&mut self) {
        self.box_active = false;
        self.picked_plane = None;
        self.preview = None;
        self.sphere.clear();
        self.cylinder_active = false;
        self.cylinder_picked_plane = None;
        self.cylinder_preview = None;
        self.torus.clear_draft();
        self.quadball_active = false;
        self.quadball_picked_plane = None;
        self.quadball_preview = None;
    }
}

pub(in crate::owner) fn freeform_feature_ids(snapshot: &DocumentSnapshot) -> BTreeSet<FeatureId> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            matches!(feature.definition(), PartFeatureDefinition::Freeform(_))
                .then_some(feature.id())
        })
        .collect()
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
    pub(in crate::owner) fn active_freeform_for(&self, document: u64) -> Option<FeatureId> {
        self.create_features
            .freeform
            .active_form
            .filter(|(doc, _)| *doc == document)
            .map(|(_, id)| id)
    }

    pub(in crate::owner) fn gui_freeform_box_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformBoxPreviewState> {
        let preview = self.create_features.freeform.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformBoxPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformBoxPreview::Ready,
                    Err(cause) => GuiFreeformBoxPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_box_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformBoxPick> {
        self.create_features
            .freeform
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_box_command(
        &mut self,
        action: GuiFreeformBoxAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformBoxAction::Open => {
                self.create_features.freeform.box_active = true;
                self.create_features.freeform.picked_plane = None;
                self.create_features.freeform.pick_target = GuiFreeformBoxPickTarget::Plane;
                self.create_features.freeform.preview = None;
                Ok(false)
            }
            GuiFreeformBoxAction::SetPickTarget(target) => {
                self.create_features.freeform.pick_target = target;
                Ok(false)
            }
            GuiFreeformBoxAction::PickOriginPlane(kind) => self.pick_freeform_origin_plane(kind),
            GuiFreeformBoxAction::Preview(request) => self.preview_freeform_box(&request),
            GuiFreeformBoxAction::Commit(request) => self.commit_freeform_box(&request),
            GuiFreeformBoxAction::Clear => {
                self.create_features.freeform.box_active = false;
                self.create_features.freeform.picked_plane = None;
                self.create_features.freeform.preview = None;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn freeform_command(
        &mut self,
        action: GuiFreeformAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformAction::OpenEdit(feature_id) => {
                let document = self.active_document_id()?;
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                let is_freeform = session
                    .snapshot()
                    .work_geometry
                    .get(feature_id)
                    .ok()
                    .is_some_and(|f| matches!(f.definition(), PartFeatureDefinition::Freeform(_)));
                if !is_freeform {
                    return Err(format!(
                        "feature {feature_id:?}: expected a Freeform feature"
                    ));
                }
                self.create_features.freeform.active_form = Some((document, feature_id));
                self.create_features.freeform.clear_all_drafts();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformAction::Finish => self.finish_active_freeform(),
        }
    }

    pub(in crate::owner) fn pick_freeform_box_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.box_active {
            return Ok(None);
        }
        let Some(plane_ref) = self.create_features.freeform.picked_plane.clone() else {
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
        self.create_features.freeform.pick_seq += 1;
        self.create_features.freeform.pick = Some(GuiFreeformBoxPick {
            document,
            generation,
            sequence: self.create_features.freeform.pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    fn pick_freeform_origin_plane(&mut self, kind: GuiOriginPlaneKind) -> Result<bool, String> {
        if !self.create_features.freeform.box_active {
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
        self.create_features.freeform.picked_plane = Some(plane_ref.clone());
        self.create_features.freeform.pick_target = GuiFreeformBoxPickTarget::Center;
        self.create_features.freeform.pick_seq += 1;
        self.create_features.freeform.pick = Some(GuiFreeformBoxPick {
            document,
            generation,
            sequence: self.create_features.freeform.pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    fn preview_freeform_box(&mut self, request: &GuiFreeformBoxRequest) -> Result<bool, String> {
        let spec = request_to_box_spec(request);
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            triangles.extend(build_freeform_box_preview_triangles(&plane, &spec));
            let scene = ViewportScene {
                background: self.part_background(),
                triangles,
            };
            let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
            self.extrusion_preview = Some((request.document, request.generation, scene, kind));
            self.part_scenes.invalidate_presentation();
            Ok(())
        });
        if result.is_err() {
            self.clear_extrusion_preview();
        }
        self.create_features.freeform.preview = Some(FreeformBoxPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_box(&mut self, request: &GuiFreeformBoxRequest) -> Result<bool, String> {
        let spec = request_to_box_spec(request);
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
                    prepare_freeform_box(session.snapshot(), spec, false)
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
                    "Add Freeform Box",
                    |snapshot, _| {
                        append_freeform_primitive(
                            snapshot,
                            existing_id,
                            FreeformPrimitive::Box(spec.clone()),
                        )
                        .map(|_| ())
                    },
                )
                .map_err(|cause| cause.to_string())?;
                existing_id
            }
        };
        self.create_features.freeform.clear_all_drafts();
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    fn finish_active_freeform(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form.take() else {
            return Ok(false);
        };
        self.create_features.freeform.clear_all_drafts();
        let needs_finish = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .work_geometry
                .get(form_id)
                .ok()
                .and_then(|f| match f.definition() {
                    PartFeatureDefinition::Freeform(def) if !def.is_finished() => {
                        Some(def.with_finished(true))
                    }
                    _ => None,
                })
        };
        if let Some(finished_def) = needs_finish {
            oblikovati_automation::edit_part_with_checkpoints(
                &mut self.files,
                &mut self.part_scenes,
                document,
                "Finish Freeform",
                |snapshot, _| replace_freeform(snapshot, form_id, finished_def.clone()),
            )
            .map_err(|cause| cause.to_string())?;
        }
        self.clear_extrusion_preview();
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(super) fn refresh_active_freeform_overlay(&mut self) -> Result<(), String> {
        let Some((document, _)) = self.create_features.freeform.active_form else {
            self.clear_extrusion_preview();
            return Ok(());
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let triangles = self.active_form_overlay_triangles(document)?;
        if triangles.is_empty() {
            self.clear_extrusion_preview();
        } else {
            let scene = ViewportScene {
                background: self.part_background(),
                triangles,
            };
            let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
            self.extrusion_preview = Some((document, generation, scene, kind));
            self.part_scenes.invalidate_presentation();
        }
        Ok(())
    }

    pub(super) fn active_form_overlay_triangles(
        &self,
        document: u64,
    ) -> Result<Vec<oblikovati_viewport::ViewportTriangle>, String> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(Vec::new());
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(Vec::new());
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(Vec::new());
        };
        // Finished forms already render as B-rep solids in the part scene.
        if def.is_finished() {
            return Ok(Vec::new());
        }
        let mut tris = Vec::new();
        for primitive in def.primitives() {
            match primitive {
                FreeformPrimitive::Box(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    tris.extend(build_freeform_box_preview_triangles(&plane, spec));
                }
                FreeformPrimitive::Sphere(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    tris.extend(build_freeform_sphere_preview_triangles(&plane, spec));
                }
                FreeformPrimitive::Cylinder(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    tris.extend(build_freeform_cylinder_preview_triangles(&plane, spec));
                }
                FreeformPrimitive::Torus(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    tris.extend(build_freeform_torus_preview_triangles(&plane, spec));
                }
                FreeformPrimitive::Quadball(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    tris.extend(build_freeform_quadball_preview_triangles(&plane, spec));
                }
            }
        }
        Ok(tris)
    }

    pub(super) fn resolve_freeform_plane_ref(
        &self,
        document: u64,
        reference: &WorkPlaneReference,
    ) -> Result<SketchPlane, String> {
        match reference {
            WorkPlaneReference::Origin(origin) => Ok(origin.plane()),
            WorkPlaneReference::Feature(id) => {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                let eval = self.part_scenes.current(session)?;
                eval.plane(*id).map_err(|cause| cause.to_string())
            }
            WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_) => {
                Ok(SketchPlane::xy())
            }
        }
    }

    pub(super) fn active_document_id(&self) -> Result<u64, String> {
        self.files
            .workspace()
            .active_document()
            .ok_or_else(|| "freeform: expected an active document".into())
    }

    pub(super) fn part_background(&self) -> [f64; 3] {
        [0.14, 0.16, 0.19]
    }
}

fn request_to_box_spec(req: &GuiFreeformBoxRequest) -> FreeformBoxSpec {
    FreeformBoxSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        length_cm: req.length_cm,
        width_cm: req.width_cm,
        height_cm: req.height_cm,
        length_faces: req.length_faces,
        width_faces: req.width_faces,
        height_faces: req.height_faces,
        direction: req.direction,
        symmetry_length: req.symmetry_length,
        symmetry_width: req.symmetry_width,
        symmetry_height: req.symmetry_height,
    }
}
