// SPDX-License-Identifier: GPL-2.0-only
//! Planar face picking, translucent preview, and placement validation for Insert iFeature (#3918).
#[path = "owner_insert_ifeature_preview.rs"]
mod preview;

use super::*;
use oblikovati_automation::{refresh_ifeature_placement, validate_ifeature_placement};
use oblikovati_gui::{
    GuiInsertIFeatureAction, GuiInsertIFeatureError, GuiInsertIFeatureErrorKind,
    GuiInsertIFeatureFacePick, GuiInsertIFeaturePlacementRequest, GuiInsertIFeatureState,
};
use oblikovati_viewport::ViewportScene;
use preview::{
    FacePlacementFrame, build_preview_triangles, load_ifeature_package,
    resolve_ifeature_display_name, to_automation_size_params,
};

#[derive(Default)]
pub(in crate::owner) struct InsertIFeatureOwnerState {
    pub(in crate::owner) active: bool,
    pick_seq: u64,
    error_seq: u64,
    pub(in crate::owner) pick: Option<GuiInsertIFeatureFacePick>,
    pub(in crate::owner) state: Option<GuiInsertIFeatureState>,
    pub(in crate::owner) error: Option<GuiInsertIFeatureError>,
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
    pub(in crate::owner) fn gui_insert_ifeature_state(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiInsertIFeatureState> {
        self.create_features
            .insert_ifeature
            .state
            .as_ref()
            .filter(|state| state.document == document && state.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_insert_ifeature_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiInsertIFeatureFacePick> {
        self.create_features
            .insert_ifeature
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_insert_ifeature_error(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiInsertIFeatureError> {
        self.create_features
            .insert_ifeature
            .error
            .as_ref()
            .filter(|err| err.document == document && err.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn insert_ifeature_command(
        &mut self,
        action: GuiInsertIFeatureAction,
    ) -> Result<bool, String> {
        match action {
            GuiInsertIFeatureAction::Open | GuiInsertIFeatureAction::OpenCatalog(_) => {
                let state = &mut self.create_features.insert_ifeature;
                state.active = true;
                state.pick = None;
                state.state = None;
                state.error = None;
                self.clear_extrusion_preview();
                Ok(false)
            }
            GuiInsertIFeatureAction::Clear => {
                let state = &mut self.create_features.insert_ifeature;
                let had = state.active
                    | state.pick.take().is_some()
                    | state.state.take().is_some()
                    | state.error.take().is_some();
                state.active = false;
                let cleared = self.clear_extrusion_preview();
                Ok(had || cleared)
            }
            GuiInsertIFeatureAction::SyncState(snapshot) => {
                self.create_features.insert_ifeature.state = Some(*snapshot);
                Ok(false)
            }
            GuiInsertIFeatureAction::PreviewPlacement(request) => {
                self.preview_insert_ifeature(&request)
            }
            GuiInsertIFeatureAction::Refresh(request) => self.refresh_insert_ifeature(&request),
            GuiInsertIFeatureAction::Finish(request) => self.finish_insert_ifeature(&request),
            GuiInsertIFeatureAction::DismissError => {
                let had = self.create_features.insert_ifeature.error.take().is_some();
                Ok(had)
            }
        }
    }

    pub(in crate::owner) fn pick_insert_ifeature_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let state = &self.create_features.insert_ifeature;
        if !state.active {
            return Ok(None);
        }
        if state
            .state
            .as_ref()
            .is_some_and(|snapshot| snapshot.open_dialog_open)
        {
            return Ok(None);
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(None);
        };
        let Some(frame) = self.resolve_planar_face_frame(document, &key)? else {
            return Ok(None);
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let owner_state = &mut self.create_features.insert_ifeature;
        owner_state.pick_seq = owner_state.pick_seq.saturating_add(1);
        owner_state.pick = Some(GuiInsertIFeatureFacePick {
            document,
            generation,
            sequence: owner_state.pick_seq,
            face_key: key,
            face_label: "Planar Face".to_owned(),
            face_span_cm: frame.span_cm,
            host_thickness_cm: frame.host_thickness_cm,
        });
        Ok(Some(true))
    }

    fn preview_insert_ifeature(
        &mut self,
        request: &GuiInsertIFeaturePlacementRequest,
    ) -> Result<bool, String> {
        let Some(frame) = self.resolve_planar_face_frame(request.document, &request.face_key)?
        else {
            self.clear_extrusion_preview();
            return Ok(false);
        };
        let triangles = build_preview_triangles(&frame, &request.size_parameters);
        let scene = ViewportScene {
            background: [0.14, 0.16, 0.19],
            triangles,
        };
        let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
        self.extrusion_preview = Some((request.document, request.generation, scene, kind));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn refresh_insert_ifeature(
        &mut self,
        request: &GuiInsertIFeaturePlacementRequest,
    ) -> Result<bool, String> {
        self.require_browser_document(request.document)?;
        let display_name = resolve_ifeature_display_name(&request.package_path);
        let Some(frame) = self.resolve_planar_face_frame(request.document, &request.face_key)?
        else {
            self.publish_insert_error(
                request.document,
                request.generation,
                GuiInsertIFeatureErrorKind::UpdateFailed,
                format!("The {display_name} feature file encountered errors during update"),
                "selected placement reference is no longer a valid planar face".to_owned(),
            );
            return Ok(true);
        };
        let params = to_automation_size_params(&request.size_parameters);
        match refresh_ifeature_placement(
            &display_name,
            &params,
            frame.span_cm,
            frame.host_thickness_cm,
        ) {
            Ok(_plan) => self.preview_insert_ifeature(request),
            Err(err) => {
                self.publish_insert_error(
                    request.document,
                    request.generation,
                    GuiInsertIFeatureErrorKind::UpdateFailed,
                    err.headline,
                    err.cause,
                );
                Ok(true)
            }
        }
    }

    fn finish_insert_ifeature(
        &mut self,
        request: &GuiInsertIFeaturePlacementRequest,
    ) -> Result<bool, String> {
        self.require_browser_document(request.document)?;
        let _package = load_ifeature_package(&request.package_path)?;
        let Some(frame) = self.resolve_planar_face_frame(request.document, &request.face_key)?
        else {
            self.publish_insert_error(
                request.document,
                request.generation,
                GuiInsertIFeatureErrorKind::PlacementFailed,
                "Failed to place iFeature".to_owned(),
                "selected placement reference is no longer a valid planar face".to_owned(),
            );
            return Ok(true);
        };
        let params = to_automation_size_params(&request.size_parameters);
        match validate_ifeature_placement(&params, frame.span_cm, frame.host_thickness_cm) {
            Ok(_plan) => {
                let state = &mut self.create_features.insert_ifeature;
                state.active = false;
                state.pick = None;
                state.state = None;
                state.error = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
            Err(err) => {
                self.publish_insert_error(
                    request.document,
                    request.generation,
                    GuiInsertIFeatureErrorKind::PlacementFailed,
                    err.headline,
                    err.cause,
                );
                Ok(true)
            }
        }
    }

    fn publish_insert_error(
        &mut self,
        document: u64,
        generation: u64,
        kind: GuiInsertIFeatureErrorKind,
        headline: String,
        cause: String,
    ) {
        let state = &mut self.create_features.insert_ifeature;
        state.error_seq = state.error_seq.saturating_add(1);
        state.error = Some(GuiInsertIFeatureError {
            document,
            generation,
            sequence: state.error_seq,
            kind,
            headline,
            cause,
        });
    }

    fn resolve_planar_face_frame(
        &self,
        document: u64,
        face_key: &[u8],
    ) -> Result<Option<FacePlacementFrame>, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.part_scenes.current(session)?;
        for body in evaluation.ordered_bodies() {
            let Ok(plane) = body.face_plane(session.history(), guid, face_key) else {
                continue;
            };
            let recipe = plane.recipe();
            let (origin, x_axis, y_axis, normal) =
                (recipe.origin, recipe.x_axis, recipe.y_axis, plane.normal());
            let vertices = body
                .vertex_positions(session.history(), guid)
                .unwrap_or_default();
            let mut min_u = f64::INFINITY;
            let mut max_u = f64::NEG_INFINITY;
            let mut min_v = f64::INFINITY;
            let mut max_v = f64::NEG_INFINITY;
            let mut min_w = f64::INFINITY;
            let mut max_w = f64::NEG_INFINITY;
            for pt in vertices {
                let d = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
                let u = dot3(d, x_axis);
                let v = dot3(d, y_axis);
                let w = dot3(d, normal);
                min_w = min_w.min(w);
                max_w = max_w.max(w);
                if w.abs() < 1e-3 {
                    min_u = min_u.min(u);
                    max_u = max_u.max(u);
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                }
            }
            let (center_uv, span_cm) = if min_u.is_finite() && min_v.is_finite() {
                (
                    [(min_u + max_u) * 0.5, (min_v + max_v) * 0.5],
                    [(max_u - min_u).abs(), (max_v - min_v).abs()],
                )
            } else {
                ([0.0, 0.0], [2.0, 2.0])
            };
            let host_thickness_cm = if min_w.is_finite() && max_w.is_finite() {
                (max_w - min_w).abs()
            } else {
                0.0
            };
            return Ok(Some(FacePlacementFrame {
                plane,
                center_uv,
                span_cm,
                host_thickness_cm,
            }));
        }
        Ok(None)
    }
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
