// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live Catmull-Clark preview, and Freeform environment lifecycle (#3918).
use super::*;
#[path = "owner_freeform_add_distance.rs"]
pub(super) mod add_distance;
#[path = "owner_freeform_bridge.rs"]
pub(super) mod bridge;
#[path = "owner_freeform_bridge_mesh.rs"]
pub(super) mod bridge_mesh;
#[path = "owner_freeform_convert.rs"]
pub(super) mod convert;
#[path = "owner_freeform_crease.rs"]
pub(super) mod crease;
#[path = "owner_freeform_crease_mesh.rs"]
pub(super) mod crease_mesh;
#[path = "owner_freeform_cylinder.rs"]
pub(super) mod cylinder;
#[path = "owner_freeform_cylinder_mesh.rs"]
pub(super) mod cylinder_mesh;
#[path = "owner_freeform_edit_form.rs"]
pub(super) mod edit_form;
#[path = "owner_freeform_edit_form_mesh.rs"]
pub(super) mod edit_form_mesh;
#[path = "owner_freeform_mesh.rs"]
pub(super) mod mesh;
#[path = "owner_freeform_overlay.rs"]
mod overlay;
#[path = "owner_freeform_plane.rs"]
pub(super) mod plane;
#[path = "owner_freeform_plane_mesh.rs"]
pub(super) mod plane_mesh;
#[path = "owner_freeform_quadball.rs"]
pub(super) mod quadball;
#[path = "owner_freeform_quadball_mesh.rs"]
pub(super) mod quadball_mesh;
#[path = "owner_freeform_sphere.rs"]
pub(super) mod sphere;
#[path = "owner_freeform_sphere_mesh.rs"]
pub(super) mod sphere_mesh;
#[path = "owner_freeform_thicken.rs"]
pub(super) mod thicken;
#[path = "owner_freeform_thicken_mesh.rs"]
pub(super) mod thicken_mesh;
#[path = "owner_freeform_torus.rs"]
mod torus;
#[path = "owner_freeform_torus_mesh.rs"]
pub(super) mod torus_mesh;
use cylinder::FreeformCylinderPreview;
use mesh::{build_freeform_box_display_triangles, intersect_ray_with_plane};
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
        freeform::FreeformPrimitive,
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    history::DocumentSnapshot,
};
use oblikovati_viewport::ViewportScene;
use overlay::request_to_box_spec;
use std::collections::BTreeSet;

pub(in crate::owner) struct FreeformBoxPreview {
    pub(super) request: GuiFreeformBoxRequest,
    result: Result<(), String>,
}

pub(in crate::owner) struct FreeformSelectThrough(pub(in crate::owner) bool);

impl Default for FreeformSelectThrough {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Default)]
pub(in crate::owner) struct FreeformOwnerState {
    pub(in crate::owner) active_form: Option<(u64, FeatureId)>,
    pub(in crate::owner) faceted_display: bool,
    pub(in crate::owner) translucent: bool,
    pub(in crate::owner) select_through: FreeformSelectThrough,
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
    pub(in crate::owner) plane: plane::FreeformPlaneOwnerState,
    pub(in crate::owner) add_distance: add_distance::FreeformAddDistanceOwnerState,
    pub(in crate::owner) crease: crease::FreeformCreaseOwnerState,
    pub(in crate::owner) thicken: thicken::FreeformThickenOwnerState,
    pub(in crate::owner) bridge: bridge::FreeformBridgeOwnerState,
    pub(in crate::owner) edit_form: edit_form::FreeformEditFormOwnerState,
    pub(in crate::owner) convert: convert::FreeformConvertOwnerState,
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
        self.plane.active = false;
        self.plane.picked_plane = None;
        self.plane.preview = None;
        self.add_distance.clear_draft();
        self.crease.clear_draft();
        self.thicken.clear();
        self.bridge.clear_draft();
        self.edit_form.clear_draft();
        self.convert.clear_draft();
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
                self.create_features.freeform.faceted_display = false;
                self.create_features.freeform.translucent = false;
                self.create_features.freeform.select_through.0 = true;
                self.create_features.freeform.clear_all_drafts();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformAction::ToggleSmooth => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                self.create_features.freeform.faceted_display =
                    !self.create_features.freeform.faceted_display;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformAction::ToggleTranslucent => self.toggle_freeform_translucent(),
            GuiFreeformAction::ToggleSelectThrough => {
                if self.create_features.freeform.active_form.is_some() {
                    self.create_features.freeform.select_through.0 =
                        !self.create_features.freeform.select_through.0;
                }
                Ok(false)
            }
            GuiFreeformAction::OpenEditForm => self.open_freeform_edit_form(),
            GuiFreeformAction::CloseEditForm => self.close_freeform_edit_form(),
            GuiFreeformAction::EditForm(action) => self.freeform_edit_form_command(action),
            GuiFreeformAction::OpenCrease
            | GuiFreeformAction::OpenUncrease
            | GuiFreeformAction::OpenBridge => Ok(false),
            GuiFreeformAction::BeginCrease(mode) => self.begin_freeform_crease(mode),
            GuiFreeformAction::CommitCrease => self.commit_freeform_crease(),
            GuiFreeformAction::CancelCrease => self.cancel_freeform_crease(),
            GuiFreeformAction::Bridge(action) => self.freeform_bridge_command(action),
            GuiFreeformAction::Finish => self.finish_active_freeform(),
            GuiFreeformAction::AddDistance(action) => self.freeform_add_distance_command(action),
            GuiFreeformAction::Convert(action) => self.freeform_convert_command(action),
        }
    }

    fn toggle_freeform_translucent(&mut self) -> Result<bool, String> {
        if self.create_features.freeform.active_form.is_none() {
            return Ok(false);
        }
        self.create_features.freeform.translucent = !self.create_features.freeform.translucent;
        self.refresh_active_freeform_overlay()?;
        Ok(true)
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
            let smooth = !self.create_features.freeform.faceted_display;
            let translucent = self.create_features.freeform.translucent;
            triangles.extend(build_freeform_box_display_triangles(
                &plane,
                &spec,
                smooth,
                translucent,
            ));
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
                self.create_features.freeform.faceted_display = false;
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
        self.create_features.freeform.faceted_display = false;
        self.create_features.freeform.translucent = false;
        self.create_features.freeform.select_through.0 = true;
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
}
