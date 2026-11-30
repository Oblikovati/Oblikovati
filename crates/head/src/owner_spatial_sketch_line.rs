// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Line authoring state, GUI snapshot, and actions.
#[path = "owner_spatial_sketch_curve_on_face.rs"]
pub(in crate::owner) mod curve_on_face;
#[path = "owner_spatial_sketch_include.rs"]
pub(in crate::owner) mod include_geometry;
#[path = "owner_spatial_sketch_intersection.rs"]
pub(in crate::owner) mod intersection;
#[path = "owner_spatial_sketch_on_face.rs"]
pub(in crate::owner) mod on_face;
#[path = "owner_spatial_sketch_smooth.rs"]
pub(in crate::owner) mod smooth;
#[path = "owner_spatial_sketch_transform.rs"]
pub(in crate::owner) mod transform;
#[path = "owner_spatial_sketch_visibility.rs"]
pub(in crate::owner) mod visibility;

use super::arc::SpatialArcToolState;
use super::bend::SpatialBendToolState;
use super::coincident::SpatialCoincidentToolState;
use super::colinear::{SpatialColinearToolState, active_spatial_status_prompt};
use super::equal::SpatialEqualToolState;
use super::fix::{SpatialFixToolState, fix_gui_fields};
use super::parallel::{SpatialParallelToolState, reset_constraint_tools, visible_parallel_glyphs};
use super::perpendicular::{SpatialPerpendicularToolState, visible_perpendicular_glyphs};
use super::pick::resolve_line_pick;
use super::spline::{SpatialSplineToolState, spline_gui_fields};
use super::tangent::{SpatialTangentToolState, visible_tangent_glyphs};
use super::*;
use oblikovati_gui::{
    GuiSpatialArcMode, GuiSpatialCandidate, GuiSpatialLastCommand, GuiSpatialLineState,
    GuiSpatialSketchAction,
};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

pub(in crate::owner) const LINE_STATUS_HINT: &str =
    "Ctrl+R to toggle Ortho Mode; Shift+Space to switch sketch plane";
pub(in crate::owner) const REPOSITION_STATUS_HINT: &str =
    "Release to accept position, press ESC to cancel";

pub(in crate::owner) use super::pick::SpatialCandidateEntry;

pub(in crate::owner) struct SpatialLineToolState {
    pub active: bool,
    pub point: super::point::SpatialPointToolState,
    pub curve_on_face: curve_on_face::SpatialCurveOnFaceToolState,
    pub include_geometry: include_geometry::SpatialIncludeGeometryToolState,
    pub intersection_curve: intersection::SpatialIntersectionToolState,
    pub arc: SpatialArcToolState,
    pub bend: SpatialBendToolState,
    pub coincident: SpatialCoincidentToolState,
    pub colinear: SpatialColinearToolState,
    pub equal: SpatialEqualToolState,
    pub fix: SpatialFixToolState,
    pub parallel: SpatialParallelToolState,
    pub perpendicular: SpatialPerpendicularToolState,
    pub tangent: SpatialTangentToolState,
    pub smooth: smooth::SpatialSmoothToolState,
    pub on_face: on_face::SpatialOnFaceToolState,
    pub trim: super::trim::SpatialTrimToolState,
    pub extend: super::extend::SpatialExtendToolState,
    pub split: super::split::SpatialSplitToolState,
    pub transform: transform::SpatialTransformToolState,
    pub mirror: super::mirror::SpatialMirrorToolState,
    pub dimension: super::dimension::SpatialDimensionToolState,
    pub spline: SpatialSplineToolState,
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
    pub constraint_visibility: oblikovati_gui::GuiConstraintVisibilityState,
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
        let (dyn_dim_vis, dyn_ang_vis, dyn_dim_txt, dyn_ang_txt) =
            st.arc
                .dynamic_hud_fields(st.dynamic_input_enabled, st.hover_point, st.plane_index);
        let status_prompt = active_spatial_status_prompt(st);
        let spatial_snap = self
            .files
            .workspace()
            .session(document)
            .ok()
            .and_then(|session| session.snapshot().sketches.spatial(sketch_id));
        let ann = super::coincident::gui_spatial_annotations(
            sketch_id,
            spatial_snap,
            st.bend.selected_annotation,
        );
        let (annotations, bend_annotations) = (ann.length, ann.bend);
        let selected_point_is_center = st
            .arc
            .selected_point
            .and_then(|(_, pid)| spatial_snap.map(|s| s.is_center_point(pid)))
            .unwrap_or(false);
        let selected_arc_construction = st
            .arc
            .selected_arc
            .and_then(|(_, aid)| {
                spatial_snap
                    .and_then(|s| s.arc(aid))
                    .map(|a| a.construction)
            })
            .unwrap_or(false);
        let selected_arc_curvature = st
            .arc
            .selected_arc
            .is_some_and(|(sid, aid)| st.arc.curvature_arcs.contains(&(sid.0, aid.0)));
        let spline_fields = spline_gui_fields(st, spatial_snap);
        let (selected_entity_fixed, visible_fix_glyphs) =
            fix_gui_fields(sketch_id, st, spatial_snap);
        Some(GuiSpatialLineState {
            active: st.active,
            point: st.point.gui_state(),
            curve_on_face: st.curve_on_face.gui_state(),
            include_geometry: st.include_geometry.gui_state(spatial_snap),
            intersection_curve: st.intersection_curve.gui_state(),
            arc_mode: st.arc.mode,
            arc_stage: st.arc.points.len() as u8,
            first_point: st.first_point.map(|(p, _, _)| p),
            triad_origin: st.triad_origin,
            plane_index: st.plane_index,
            ortho_guides: st.ortho_guides,
            dynamic_input_enabled: st.dynamic_input_enabled,
            dynamic_input_visible,
            dynamic_dimension_visible: dyn_dim_vis,
            dynamic_angle_visible: dyn_ang_vis,
            dynamic_dimension_text: dyn_dim_txt,
            dynamic_angle_text: dyn_ang_txt,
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
            selected_line_construction: spline_fields.selected_line_construction,
            selected_arc: st.arc.selected_arc,
            selected_spline: spline_fields.selected_spline,
            selected_spline_construction: spline_fields.selected_spline_construction,
            selected_spline_curvature: spline_fields.selected_spline_curvature,
            selected_spline_polygon_visible: spline_fields.selected_spline_polygon_visible,
            selected_point: st.arc.selected_point,
            selected_point_is_center,
            selected_point_spline_polygon_visible: spline_fields
                .selected_point_spline_polygon_visible,
            selected_arc_construction,
            selected_arc_curvature,
            hovered_arc: st.arc.hovered_arc,
            hovered_point: st.arc.hovered_point,
            context_overlap_available: st.arc.context_overlap_pos.is_some(),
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
            last_command: st.arc.last_command,
            status_prompt,
            hud_pixel: st.hud_pixel,
            length_annotations: annotations,
            bend_active: st.bend.active,
            bend_radius_text: st.bend.radius_text.clone(),
            bend_equal: st.bend.equal,
            trim_active: st.trim.active,
            extend_active: st.extend.active,
            split_active: st.split.active,
            transform: st.transform.gui_state(),
            mirror: st.mirror.gui_state(),
            dimension: st.dimension.gui_state(sketch_id, spatial_snap),
            coincident_active: st.coincident.active,
            coincident_has_first: st.coincident.first.is_some(),
            colinear_active: st.colinear.active,
            colinear_has_first: st.colinear.first_line.is_some(),
            equal_active: st.equal.active,
            equal_has_first: st.equal.first_entity.is_some(),
            fix_active: st.fix.active,
            parallel_active: st.parallel.active,
            parallel_has_first: st.parallel.first_line.is_some(),
            parallel_axis: st.parallel.axis,
            parallel_highlighted_plane: st.parallel.highlighted_plane,
            perpendicular_active: st.perpendicular.active,
            perpendicular_has_first: st.perpendicular.first_line.is_some(),
            tangent_active: st.tangent.active,
            tangent_has_first: st.tangent.first_spline.is_some(),
            smooth_active: st.smooth.active,
            smooth_has_first: st.smooth.first_spline.is_some(),
            on_face_active: st.on_face.active,
            on_face_has_source: st.on_face.source_point.is_some(),
            show_constraints_pick: st.fix.show_constraints_pick,
            selected_entity_fixed,
            visible_fix_glyphs,
            visible_parallel_glyphs: visible_parallel_glyphs(sketch_id, st, spatial_snap),
            visible_perpendicular_glyphs: visible_perpendicular_glyphs(sketch_id, st, spatial_snap),
            visible_tangent_glyphs: visible_tangent_glyphs(sketch_id, st, spatial_snap),
            visible_smooth_glyphs: smooth::visible_smooth_glyphs(sketch_id, st, spatial_snap),
            visible_coincident_glyphs: visibility::visible_coincident_glyphs(
                sketch_id,
                st,
                spatial_snap,
            ),
            visible_axis_glyphs: visibility::visible_axis_glyphs(sketch_id, st, spatial_snap),
            visible_on_face_glyphs: visibility::visible_on_face_glyphs(sketch_id, st, spatial_snap),
            constraint_visibility: st.constraint_visibility,
            selected_bend_annotation: st.bend.selected_annotation,
            selected_axis_constraint: st.bend.selected_axis_constraint,
            bend_annotations,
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
        if let Some(res) = self.dispatch_spatial_curve_on_face_action(document, &action) {
            return res;
        }
        if let Some(res) = self.dispatch_spatial_intersection_action(document, &action) {
            return res;
        }
        if let Some(res) = self.dispatch_spatial_constraint_action(action.clone()) {
            return res;
        }
        let st = &mut self.create_features.spatial_sketch.line;
        match action {
            GuiSpatialSketchAction::StartLine | GuiSpatialSketchAction::RepeatLine => {
                st.active = true;
                st.point.active = false;
                st.point.clear_coords();
                st.arc.mode = None;
                st.arc.points.clear();
                st.arc.clear_selection();
                st.bend.active = false;
                st.bend.clear_selection();
                reset_constraint_tools(st);
                st.clear_pending_input();
                st.selected_line = None;
                st.reposition_preview = false;
                st.selected_constraint = None;
                st.coincident_error = false;
                st.candidates.clear();
                st.last_command_was_line = true;
                st.arc.last_command = GuiSpatialLastCommand::Line;
                Ok(true)
            }
            GuiSpatialSketchAction::StartPoint | GuiSpatialSketchAction::RepeatPoint => {
                Ok(self.start_spatial_point())
            }
            GuiSpatialSketchAction::ToggleCenterPointMode => {
                self.toggle_spatial_center_point_mode(document)
            }
            GuiSpatialSketchAction::StartArcThreePoint
            | GuiSpatialSketchAction::RepeatArcThreePoint => {
                st.bend.active = false;
                Ok(self.start_spatial_arc(GuiSpatialArcMode::ThreePoint))
            }
            GuiSpatialSketchAction::StartArcCenterPoint
            | GuiSpatialSketchAction::RepeatArcCenterPoint => {
                st.bend.active = false;
                Ok(self.start_spatial_arc(GuiSpatialArcMode::CenterPoint))
            }
            GuiSpatialSketchAction::StartBend => Ok(self.start_spatial_bend()),
            GuiSpatialSketchAction::CloseBend => Ok(self.close_spatial_bend()),
            GuiSpatialSketchAction::ToggleBendEqual(enabled) => {
                st.bend.equal = enabled;
                Ok(true)
            }
            GuiSpatialSketchAction::SetBendRadiusText(text) => {
                st.bend.radius_text = text;
                Ok(true)
            }
            GuiSpatialSketchAction::ApplyFixToSelected => {
                self.apply_spatial_fix_to_selected(document)
            }
            GuiSpatialSketchAction::RemoveFixFromSelected => {
                self.remove_spatial_fix_from_selected(document)
            }
            GuiSpatialSketchAction::DeleteSelectedEntity => {
                self.delete_selected_spatial_entity(document)
            }
            GuiSpatialSketchAction::DeleteSelectedConstraints => Ok(true),
            GuiSpatialSketchAction::ToggleConstruction
            | GuiSpatialSketchAction::ToggleSelectedArcConstruction => {
                self.toggle_spatial_construction(document)
            }
            GuiSpatialSketchAction::ToggleSelectedArcCurvature => {
                Ok(self.toggle_selected_arc_curvature())
            }
            GuiSpatialSketchAction::ToggleSelectedSplineCurvature => {
                Ok(self.toggle_selected_spline_curvature())
            }
            GuiSpatialSketchAction::ToggleSelectedSplinePolygonVisibility => {
                self.toggle_selected_spline_polygon_visibility(document)
            }
            GuiSpatialSketchAction::ActivateSplineHandle => {
                self.activate_selected_spline_handle(document)
            }
            GuiSpatialSketchAction::ToggleSelectedPointCenterPoint => {
                self.toggle_selected_point_center_point(document)
            }
            GuiSpatialSketchAction::OpenSelectOther => {
                let target = st.arc.context_overlap_pos.or(st.arc.last_pick_pos);
                if let Some(pos) = target {
                    self.open_spatial_candidate_list_near(document, pos, 0.35)
                } else {
                    Ok(false)
                }
            }
            GuiSpatialSketchAction::CancelLine => {
                st.active = false;
                st.point.active = false;
                st.point.clear_coords();
                st.arc.mode = None;
                st.arc.points.clear();
                st.bend.active = false;
                reset_constraint_tools(st);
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
                st.arc.clear_selection();
                st.bend.clear_selection();
                st.spline.clear_selection();
                st.tangent.canceled_spline = None;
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
        if let Some(handled) = self.pick_spatial_constraint_tool(document, sketch_id, ray, tol)? {
            return Ok(Some(handled));
        }
        if !self.create_features.spatial_sketch.line.tool_active() {
            return self.pick_spatial_ready_mode(document, sketch_id, ray, tol);
        }
        if let Some(res) = self.pick_spatial_draw_tool(document, sketch_id, ray, tol) {
            return res.map(Some);
        }
        if let Some(handled) = self.pick_spatial_face_draw_tool(document, sketch_id, ray)? {
            return Ok(Some(handled));
        }
        if self.create_features.spatial_sketch.line.point.active {
            return self
                .place_spatial_point(document, sketch_id, ray, tol)
                .map(Some);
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
        if self.create_features.spatial_sketch.line.arc.mode.is_some() {
            return self
                .place_spatial_arc_point(
                    document,
                    sketch_id,
                    resolved.position,
                    resolved.existing_point,
                    resolved.pick_cue,
                )
                .map(Some);
        }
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
}
