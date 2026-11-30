// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live Catmull-Clark preview, and Freeform environment lifecycle (#3918).
use super::*;
#[path = "owner_freeform_add_distance.rs"]
pub(super) mod add_distance;
#[path = "owner_freeform_align.rs"]
pub(super) mod align;
#[path = "owner_freeform_align_mesh.rs"]
pub(super) mod align_mesh;
#[path = "owner_freeform_box.rs"]
mod box_ops;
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
#[path = "owner_freeform_flatten.rs"]
pub(super) mod flatten;
#[path = "owner_freeform_flatten_math.rs"]
pub(super) mod flatten_math;
#[path = "owner_freeform_insert_edge.rs"]
pub(super) mod insert_edge;
#[path = "owner_freeform_make_uniform.rs"]
pub(super) mod make_uniform;
#[path = "owner_freeform_make_uniform_mesh.rs"]
pub(super) mod make_uniform_mesh;
#[path = "owner_freeform_match_edge.rs"]
pub(super) mod match_edge;
#[path = "owner_freeform_match_edge_mesh.rs"]
pub(super) mod match_edge_mesh;
#[path = "owner_freeform_mesh.rs"]
pub(super) mod mesh;
#[path = "owner_freeform_mirror.rs"]
pub(super) mod mirror;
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
#[path = "owner_freeform_subdivide.rs"]
pub(super) mod subdivide;
#[path = "owner_freeform_subdivide_mesh.rs"]
pub(super) mod subdivide_mesh;
#[path = "owner_freeform_symmetry.rs"]
pub(super) mod symmetry;
#[path = "owner_freeform_thicken.rs"]
pub(super) mod thicken;
#[path = "owner_freeform_thicken_mesh.rs"]
pub(super) mod thicken_mesh;
#[path = "owner_freeform_torus.rs"]
mod torus;
#[path = "owner_freeform_torus_mesh.rs"]
pub(super) mod torus_mesh;
#[path = "owner_freeform_weld.rs"]
pub(super) mod weld;
use cylinder::FreeformCylinderPreview;
use mesh::intersect_ray_with_plane;
use oblikovati_gui::{
    GuiFreeformAction, GuiFreeformBoxAction, GuiFreeformBoxPick, GuiFreeformBoxPickTarget,
    GuiFreeformBoxPreview, GuiFreeformBoxPreviewState, GuiFreeformBoxRequest,
    GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget, GuiFreeformQuadballPick,
    GuiFreeformQuadballPickTarget,
};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition, work_plane::WorkPlaneReference},
    history::DocumentSnapshot,
};
use std::collections::BTreeSet;

pub(in crate::owner) struct FreeformBoxPreview {
    pub(super) request: GuiFreeformBoxRequest,
    pub(super) result: Result<(), String>,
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
    pub(in crate::owner) convert: convert::FreeformConvertOwnerState,
    pub(in crate::owner) insert_edge: insert_edge::FreeformInsertEdgeOwnerState,
    pub(in crate::owner) symmetry: symmetry::FreeformSymmetryOwnerState,
    pub(in crate::owner) flatten: flatten::FreeformFlattenOwnerState,
    pub(in crate::owner) subdivide: subdivide::FreeformSubdivideOwnerState,
    pub(in crate::owner) match_edge: match_edge::FreeformMatchEdgeOwnerState,
    pub(in crate::owner) weld: weld::FreeformWeldOwnerState,
    pub(in crate::owner) make_uniform: make_uniform::FreeformMakeUniformOwnerState,
    pub(in crate::owner) align: align::FreeformAlignOwnerState,
    pub(in crate::owner) edit_form: edit_form::FreeformEditFormOwnerState,
    pub(in crate::owner) mirror: mirror::FreeformMirrorOwnerState,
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
        self.convert.clear_draft();
        self.insert_edge.clear_draft();
        self.symmetry.clear();
        self.flatten.clear_draft();
        self.subdivide.clear_draft();
        self.match_edge.clear_draft();
        self.weld.clear_draft();
        self.make_uniform.clear_draft();
        self.align.clear_draft();
        self.edit_form.clear_draft();
        self.mirror.clear_draft();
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
            | GuiFreeformAction::OpenBridge
            | GuiFreeformAction::OpenMergeEdges
            | GuiFreeformAction::OpenWeldVertices
            | GuiFreeformAction::OpenMakeUniform
            | GuiFreeformAction::OpenAlignForm => Ok(false),
            GuiFreeformAction::BeginCrease(mode) => self.begin_freeform_crease(mode),
            GuiFreeformAction::CommitCrease => self.commit_freeform_crease(),
            GuiFreeformAction::CancelCrease => self.cancel_freeform_crease(),
            GuiFreeformAction::BeginWeldVertices(mode, tol) => self.begin_freeform_weld(mode, tol),
            GuiFreeformAction::SetWeldMode(mode, tol) => self.set_freeform_weld_mode(mode, tol),
            GuiFreeformAction::CommitWeldVertices => self.commit_freeform_weld(),
            GuiFreeformAction::CancelWeldVertices => self.cancel_freeform_weld(),
            GuiFreeformAction::Bridge(action) => self.freeform_bridge_command(action),
            GuiFreeformAction::OpenSymmetry => {
                self.create_features.freeform.symmetry.open();
                Ok(false)
            }
            GuiFreeformAction::SetSymmetryTarget(target) => {
                self.create_features.freeform.symmetry.target = target;
                Ok(false)
            }
            GuiFreeformAction::CloseSymmetry => {
                self.create_features.freeform.symmetry.clear();
                Ok(false)
            }
            GuiFreeformAction::Subdivide(sub) => self.freeform_subdivide_command(sub),
            GuiFreeformAction::Finish => self.finish_active_freeform(),
            GuiFreeformAction::AddDistance(action) => self.freeform_add_distance_command(action),
            GuiFreeformAction::Convert(action) => self.freeform_convert_command(action),
            GuiFreeformAction::InsertEdge(action) => self.freeform_insert_edge_command(action),
            GuiFreeformAction::MatchEdge(action) => self.freeform_match_edge_command(action),
            GuiFreeformAction::MakeUniform(action) => self.freeform_make_uniform_command(action),
            GuiFreeformAction::AlignForm(action) => self.freeform_align_command(action),
            GuiFreeformAction::Mirror(action) => self.freeform_mirror_command(action),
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

    pub(in crate::owner) fn pick_active_freeform_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if let Some(c) = self.pick_freeform_match_edge_geometry(document, line, depth_window)? {
            return Ok(Some(c));
        }
        if let Some(c) = self.pick_freeform_convert_geometry(document, line, depth_window)? {
            return Ok(Some(c));
        }
        for picker in [
            Self::pick_freeform_crease_geometry,
            Self::pick_freeform_bridge_geometry,
            Self::pick_freeform_make_uniform_geometry,
            Self::pick_freeform_align_geometry,
            Self::pick_freeform_edit_form_geometry,
            Self::pick_freeform_box_geometry,
            Self::pick_freeform_sphere_geometry,
            Self::pick_freeform_cylinder_geometry,
            Self::pick_freeform_torus_geometry,
            Self::pick_freeform_quadball_geometry,
            Self::pick_freeform_plane_geometry,
            Self::pick_freeform_add_distance_geometry,
            Self::pick_freeform_thicken_geometry,
            Self::pick_freeform_insert_edge_geometry,
            Self::pick_freeform_symmetry_geometry,
            Self::pick_freeform_flatten_geometry,
            Self::pick_freeform_subdivide_geometry,
            Self::pick_freeform_weld_geometry,
        ] {
            if let Some(c) = picker(self, document, line)? {
                return Ok(Some(c));
            }
        }
        Ok(None)
    }
}
