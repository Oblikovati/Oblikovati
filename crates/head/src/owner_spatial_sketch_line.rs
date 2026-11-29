// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Line authoring state, GUI snapshot, and actions.
use super::overlay::plane_basis;
use super::pick::{parse_leading_number, resolve_line_pick};
use super::*;
use oblikovati_gui::{
    GuiSpatialCandidate, GuiSpatialCandidateKind, GuiSpatialLineState, GuiSpatialSketchAction,
};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

pub(in crate::owner) const LINE_STATUS_HINT: &str =
    "Ctrl+R to toggle Ortho Mode; Shift+Space to switch sketch plane";
pub(in crate::owner) const REPOSITION_STATUS_HINT: &str =
    "Release to accept position, press ESC to cancel";

#[derive(Clone, Debug)]
pub(in crate::owner) struct SpatialCandidateEntry {
    pub label: String,
    pub kind: GuiSpatialCandidateKind,
    pub position: [f64; 3],
    pub sketch_id: DocumentSketchId,
    pub point_id: Option<SketchEntityId>,
    pub line_id: Option<SketchEntityId>,
    pub constraint_id: Option<SketchEntityId>,
}

pub(in crate::owner) struct SpatialLineToolState {
    pub active: bool,
    pub first_point: Option<([f64; 3], Option<SketchEntityId>, Option<SketchEntityId>)>,
    pub triad_origin: [f64; 3],
    pub plane_index: u8,
    pub ortho_guides: bool,
    pub dynamic_input_enabled: bool,
    pub length_text: String,
    pub length_locked: bool,
    pub length_tooltip: Option<String>,
    pub second_text: String,
    pub second_active: bool,
    pub snap_object: bool,
    pub infer_constraints: bool,
    pub show_constraints: bool,
    pub coincident_error: bool,
    pub selected_line: Option<(DocumentSketchId, SketchEntityId)>,
    pub reposition_preview: bool,
    pub selected_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_cue: Option<String>,
    pub candidates: Vec<SpatialCandidateEntry>,
    pub last_command_was_line: bool,
    pub hover_point: Option<[f64; 3]>,
    pub hud_pixel: [i32; 2],
}

impl Default for SpatialLineToolState {
    fn default() -> Self {
        Self {
            active: false,
            first_point: None,
            triad_origin: [0.0, 0.0, 0.0],
            plane_index: 0,
            ortho_guides: true,
            dynamic_input_enabled: true,
            length_text: String::new(),
            length_locked: false,
            length_tooltip: None,
            second_text: String::new(),
            second_active: false,
            snap_object: true,
            infer_constraints: true,
            show_constraints: false,
            coincident_error: false,
            selected_line: None,
            reposition_preview: false,
            selected_constraint: None,
            pick_cue: None,
            candidates: Vec::new(),
            last_command_was_line: false,
            hover_point: None,
            hud_pixel: [420, 320],
        }
    }
}

impl SpatialLineToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.clear_pending_input();
        self.selected_line = None;
        self.reposition_preview = false;
        self.selected_constraint = None;
        self.pick_cue = None;
        self.candidates.clear();
        self.coincident_error = false;
        self.hover_point = None;
    }

    pub(in crate::owner) fn clear_pending_input(&mut self) {
        self.first_point = None;
        self.length_text.clear();
        self.length_locked = false;
        self.length_tooltip = None;
        self.second_text.clear();
        self.second_active = false;
    }

    pub(in crate::owner) fn preview_endpoint(&self) -> Option<[f64; 3]> {
        let (start, _, _) = self.first_point?;
        if let Some(len_mm) = parse_leading_number(&self.length_text)
            && len_mm > 0.0
        {
            let len_cm = len_mm * 0.1;
            let angle_deg = parse_leading_number(&self.second_text).unwrap_or(0.0);
            let (u, v) = plane_basis(self.plane_index);
            let rad = angle_deg.to_radians();
            let dir = [
                u[0] * rad.cos() + v[0] * rad.sin(),
                u[1] * rad.cos() + v[1] * rad.sin(),
                u[2] * rad.cos() + v[2] * rad.sin(),
            ];
            return Some([
                start[0] + dir[0] * len_cm,
                start[1] + dir[1] * len_cm,
                start[2] + dir[2] * len_cm,
            ]);
        }
        self.hover_point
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
    pub(in crate::owner) fn gui_spatial_line_state(
        &self,
        document: u64,
    ) -> Option<GuiSpatialLineState> {
        let sketch_id = self.active_spatial_sketch_for(document)?;
        let st = &self.create_features.spatial_sketch.line;
        let dynamic_input_visible =
            st.active && st.first_point.is_some() && st.dynamic_input_enabled;
        let status_prompt = if st.active {
            Some(LINE_STATUS_HINT.to_owned())
        } else if st.reposition_preview {
            Some(REPOSITION_STATUS_HINT.to_owned())
        } else {
            None
        };
        let annotations = self
            .files
            .workspace()
            .session(document)
            .ok()
            .and_then(|session| session.snapshot().sketches.spatial(sketch_id))
            .map(|sketch| {
                sketch
                    .length_annotations()
                    .iter()
                    .map(|ann| ([0, 0], format_clean(ann.value_mm)))
                    .collect()
            })
            .unwrap_or_default();
        Some(GuiSpatialLineState {
            active: st.active,
            first_point: st.first_point.map(|(p, _, _)| p),
            triad_origin: st.triad_origin,
            plane_index: st.plane_index,
            ortho_guides: st.ortho_guides,
            dynamic_input_enabled: st.dynamic_input_enabled,
            dynamic_input_visible,
            length_text: st.length_text.clone(),
            length_locked: st.length_locked,
            length_tooltip: st.length_tooltip.clone(),
            second_text: st.second_text.clone(),
            second_active: st.second_active,
            snap_object: st.snap_object,
            infer_constraints: st.infer_constraints,
            show_constraints: st.show_constraints,
            coincident_error: st.coincident_error,
            selected_line: st.selected_line,
            reposition_preview: st.reposition_preview,
            selected_constraint: st.selected_constraint,
            pick_cue: st.pick_cue.clone(),
            candidates: st
                .candidates
                .iter()
                .map(|c| GuiSpatialCandidate {
                    label: c.label.clone(),
                    kind: c.kind,
                })
                .collect(),
            last_command_was_line: st.last_command_was_line,
            status_prompt,
            hud_pixel: st.hud_pixel,
            length_annotations: annotations,
        })
    }

    pub(in crate::owner) fn spatial_line_action(
        &mut self,
        document: u64,
        action: GuiSpatialSketchAction,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let st = &mut self.create_features.spatial_sketch.line;
        match action {
            GuiSpatialSketchAction::StartLine | GuiSpatialSketchAction::RepeatLine => {
                st.active = true;
                st.clear_pending_input();
                st.selected_line = None;
                st.reposition_preview = false;
                st.selected_constraint = None;
                st.coincident_error = false;
                st.candidates.clear();
                st.last_command_was_line = true;
                Ok(true)
            }
            GuiSpatialSketchAction::CancelLine => {
                st.active = false;
                st.clear_pending_input();
                st.coincident_error = false;
                st.candidates.clear();
                Ok(true)
            }
            GuiSpatialSketchAction::ToggleOrthoMode => {
                st.ortho_guides = !st.ortho_guides;
                Ok(true)
            }
            GuiSpatialSketchAction::CyclePlaneGuide => {
                st.plane_index = (st.plane_index + 1) % 4;
                Ok(true)
            }
            GuiSpatialSketchAction::ToggleDynamicInput(enabled) => {
                st.dynamic_input_enabled = enabled;
                Ok(true)
            }
            GuiSpatialSketchAction::ToggleSnapObject(enabled) => {
                st.snap_object = enabled;
                Ok(true)
            }
            GuiSpatialSketchAction::ToggleInferConstraints(enabled) => {
                st.infer_constraints = enabled;
                Ok(true)
            }
            GuiSpatialSketchAction::ToggleShowConstraints(enabled) => {
                st.show_constraints = enabled;
                Ok(true)
            }
            GuiSpatialSketchAction::DismissCoincidentError => {
                st.coincident_error = false;
                Ok(true)
            }
            GuiSpatialSketchAction::CloseCandidateList => {
                st.candidates.clear();
                Ok(true)
            }
            GuiSpatialSketchAction::ClearSelection => {
                st.selected_line = None;
                st.reposition_preview = false;
                st.selected_constraint = None;
                st.candidates.clear();
                Ok(true)
            }
            GuiSpatialSketchAction::SelectCandidate(index) => {
                self.apply_spatial_candidate(document, sketch_id, index)
            }
            GuiSpatialSketchAction::OpenCandidatesAt(target) => {
                self.open_spatial_candidate_list_near(document, target, 0.35)
            }
            GuiSpatialSketchAction::HideSelectedConstraint => {
                self.hide_selected_spatial_constraint(document)
            }
            _ => Ok(false),
        }
    }

    fn apply_spatial_candidate(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        index: usize,
    ) -> Result<bool, String> {
        let Some(entry) = self
            .create_features
            .spatial_sketch
            .line
            .candidates
            .get(index)
            .cloned()
        else {
            return Ok(false);
        };
        self.create_features.spatial_sketch.line.candidates.clear();
        if !self.create_features.spatial_sketch.line.active {
            if let Some(cid) = entry.constraint_id {
                self.create_features.spatial_sketch.line.selected_constraint =
                    Some((entry.sketch_id, cid));
                self.create_features.spatial_sketch.line.selected_line = None;
                self.create_features.spatial_sketch.line.reposition_preview = false;
            } else if let Some(lid) = entry.line_id {
                self.create_features.spatial_sketch.line.selected_line =
                    Some((entry.sketch_id, lid));
                self.create_features.spatial_sketch.line.selected_constraint = None;
            }
            return Ok(true);
        }
        let existing_pt = (entry.sketch_id == sketch_id)
            .then_some(entry.point_id)
            .flatten();
        self.place_spatial_line_point(document, sketch_id, entry.position, existing_pt, None, None)
    }

    fn hide_selected_spatial_constraint(&mut self, document: u64) -> Result<bool, String> {
        let Some((sketch_id, constraint_id)) =
            self.create_features.spatial_sketch.line.selected_constraint
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Hide Constraint", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let points = current.points().to_vec();
                let lines = current.lines().to_vec();
                let mut constraints = current.constraints().to_vec();
                let annotations = current.length_annotations().to_vec();
                if let Some(slot) = constraints.iter_mut().find(|c| c.id == constraint_id) {
                    slot.hidden = true;
                }
                let updated =
                    current.with_lines_and_constraints(points, lines, constraints, annotations)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features.spatial_sketch.line.selected_constraint = None;
        Ok(true)
    }

    pub(in crate::owner) fn pick_spatial_line_viewport(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(None);
        };
        let tol = tolerance.unwrap_or(0.35).max(0.25);
        if !self.create_features.spatial_sketch.line.active {
            return self.pick_spatial_ready_mode(document, sketch_id, ray, tol);
        }
        let snap = self.create_features.spatial_sketch.line.snap_object;
        let infer = self.create_features.spatial_sketch.line.infer_constraints;
        let plane_index = self.create_features.spatial_sketch.line.plane_index;
        let triad_origin = self.create_features.spatial_sketch.line.triad_origin;
        let resolved = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let eval = self.part_scenes.current(session).ok();
            let planes =
                eval.map(|e| e as &dyn oblikovati_model::feature::work_plane::WorkPlaneResolver);
            resolve_line_pick(
                session.snapshot(),
                planes,
                sketch_id,
                ray,
                tol,
                snap,
                infer,
                plane_index,
                triad_origin,
            )
        };
        self.place_spatial_line_point(
            document,
            sketch_id,
            resolved.position,
            resolved.existing_point,
            resolved.coincident_curve,
            resolved.pick_cue,
        )
        .map(Some)
    }

    fn pick_spatial_ready_mode(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(Some(false));
        };
        let hit_line = spatial.lines().iter().find(|line| {
            spatial
                .line_endpoints(line)
                .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
        });
        let st = &mut self.create_features.spatial_sketch.line;
        if let Some(line) = hit_line {
            st.selected_line = Some((sketch_id, line.id));
            st.reposition_preview = true;
            st.selected_constraint = None;
            st.candidates.clear();
            return Ok(Some(true));
        }
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.candidates.clear();
        Ok(Some(true))
    }
}
