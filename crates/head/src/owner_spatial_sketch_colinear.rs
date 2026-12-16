// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Colinear constraint tool.
use super::line::{LINE_STATUS_HINT, REPOSITION_STATUS_HINT, SpatialLineToolState};
use super::parallel::reset_constraint_tools;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketchColinearConstraint, align_segment_colinear_to_line},
};

pub(in crate::owner) const COLINEAR_FIRST_PROMPT: &str = "Select line";
pub(in crate::owner) const COLINEAR_SECOND_PROMPT: &str = "Select line, plane or axis";

#[derive(Default)]
pub(in crate::owner) struct SpatialColinearToolState {
    pub active: bool,
    pub first_line: Option<(DocumentSketchId, SketchEntityId)>,
}

impl SpatialColinearToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first_line = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.first_line.is_some() {
            COLINEAR_SECOND_PROMPT
        } else {
            COLINEAR_FIRST_PROMPT
        })
    }
}

impl SpatialLineToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.point.reset_for_sketch();
        self.arc.reset_for_sketch();
        self.bend.reset_for_sketch();
        reset_constraint_tools(self);
        self.dimension.reset_for_sketch();
        self.fix.reset_for_sketch();
        self.spline.reset_for_sketch();
        self.equation_curve.reset_for_sketch();
        self.helix.reset_for_sketch();
        self.clear_pending_input();
        self.selected_line = None;
        self.hovered_line = None;
        self.hovered_axis_constraint = None;
        self.planar_selection = None;
        self.hovered_planar = None;
        self.reposition_preview = false;
        self.selected_constraint = None;
        self.pick_cue = None;
        self.candidates.clear();
        self.coincident_error = false;
        self.hover_point = None;
    }

    pub(in crate::owner) fn tool_active(&self) -> bool {
        self.active
            || self.point.active
            || self.spline.active
            || self.curve_on_face.active
            || self.include_geometry.active
            || self.intersection_curve.active
            || self.project_to_surface.active
            || self.equation_curve.active
            || self.arc.mode.is_some()
            || self.bend.active
            || self.coincident.active
            || self.colinear.active
            || self.dimension.active
            || self.equal.active
            || self.parallel.active
            || self.perpendicular.active
            || self.tangent.active
            || self.smooth.active
            || self.on_face.active
            || self.trim.active
            || self.extend.active
            || self.split.active
            || self.transform.active
            || self.mirror.active
            || self.silhouette.active
            || self.fix.any_active()
    }

    pub(in crate::owner) fn clear_pending_input(&mut self) {
        self.first_point = None;
        self.length_text.clear();
        self.length_locked = false;
        self.length_tooltip = None;
        self.second_text.clear();
        self.second_active = false;
    }

    pub(in crate::owner) fn cancel_line_tool(&mut self) {
        self.active = false;
        self.point.active = false;
        self.point.clear_coords();
        self.arc.mode = None;
        self.arc.points.clear();
        self.bend.active = false;
        super::parallel::reset_constraint_tools(self);
        self.clear_pending_input();
        self.coincident_error = false;
        self.candidates.clear();
    }

    pub(in crate::owner) fn clear_hover_only(&mut self) -> bool {
        let had = self.hovered_line.is_some()
            || self.hovered_axis_constraint.is_some()
            || self.hovered_planar.is_some()
            || self.arc.hovered_arc.is_some()
            || self.arc.hovered_point.is_some()
            || self.spline.hovered_spline.is_some()
            || self.spline.hovered_axis_constraint.is_some()
            || self.spline.hovered_handle_constraint.is_some()
            || self.equation_curve.hovered_curve.is_some()
            || self.helix.hovered_helix.is_some();
        self.hovered_line = None;
        self.hovered_axis_constraint = None;
        self.hovered_planar = None;
        self.arc.hovered_arc = None;
        self.arc.hovered_point = None;
        self.spline.clear_hover();
        self.equation_curve.hovered_curve = None;
        self.helix.hovered_helix = None;
        had
    }

    pub(in crate::owner) fn has_any_selection(&self) -> bool {
        self.selected_line.is_some()
            || self.selected_constraint.is_some()
            || self.arc.selected_arc.is_some()
            || self.arc.selected_point.is_some()
            || self.spline.has_selection()
            || self.curve_on_face.selected_curve.is_some()
            || self.include_geometry.selected_curve.is_some()
            || self.equation_curve.selected_curve.is_some()
            || self.helix.has_selection()
            || self.bend.selected_annotation.is_some()
            || self.bend.selected_axis_constraint.is_some()
            || self.dimension.selected_dimension.is_some()
            || self.planar_selection.is_some()
    }

    pub(in crate::owner) fn clear_all_selections(&mut self) {
        self.selected_line = None;
        self.reposition_preview = false;
        self.selected_constraint = None;
        self.arc.clear_selection();
        self.bend.clear_selection();
        self.spline.clear_selection();
        self.curve_on_face.clear_selection();
        self.include_geometry.clear_selection();
        self.equation_curve.clear_selection();
        self.helix.clear_selection();
        self.dimension.selected_dimension = None;
        self.planar_selection = None;
        self.clear_hover_only();
        self.tangent.canceled_spline = None;
        self.candidates.clear();
    }
}

pub(in crate::owner) fn active_spatial_status_prompt(st: &SpatialLineToolState) -> Option<String> {
    if let Some(prompt) = st.intersection_curve.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.dimension.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.trim.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.extend.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.split.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.transform.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.mirror.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.silhouette.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.fix.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.parallel.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.perpendicular.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.tangent.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.smooth.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.on_face.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.curve_on_face.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.include_geometry.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.project_to_surface.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.equation_curve.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.equal.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.colinear.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.coincident.status_prompt() {
        Some(prompt.to_owned())
    } else if let Some(prompt) = st.arc.status_prompt() {
        Some(prompt.to_owned())
    } else if st.active {
        Some(LINE_STATUS_HINT.to_owned())
    } else if st.reposition_preview {
        Some(REPOSITION_STATUS_HINT.to_owned())
    } else {
        None
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_colinear(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
        st.colinear.active = true;
        st.colinear.first_line = None;
        true
    }

    pub(in crate::owner) fn pick_spatial_colinear(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some(line_id) = self.query_spatial_sketch(document, sketch_id, |s| {
            super::shared::pick_spatial_line_by_ray(s, ray, tol)
        })?
        else {
            return Ok(false);
        };
        let Some((first_sketch, first_id)) =
            self.create_features.spatial_sketch.line.colinear.first_line
        else {
            self.create_features.spatial_sketch.line.colinear.first_line =
                Some((sketch_id, line_id));
            return Ok(true);
        };
        if first_sketch != sketch_id || first_id == line_id {
            return Ok(true);
        }
        self.apply_spatial_colinear_pair(document, sketch_id, first_id, line_id)?;
        self.create_features.spatial_sketch.line.colinear.first_line = None;
        Ok(true)
    }

    fn apply_spatial_colinear_pair(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        first_id: SketchEntityId,
        second_id: SketchEntityId,
    ) -> Result<(), String> {
        self.update_spatial_sketch(document, sketch_id, "3D Colinear", |current, ids| {
            let (ref_id, mov_id) =
                super::shared::order_by_fix_priority(&current, first_id, second_id);
            let pair = super::shared::resolve_line_pair_endpoints(&current, ref_id, mov_id)?;
            let (new_a, new_b) =
                align_segment_colinear_to_line(pair.mov_a, pair.mov_b, pair.ref_a, pair.ref_b)?;
            let points =
                super::shared::updated_points_for_segment(&current, pair.mov_endpoints, new_a, new_b);
            let mut colinear = current.colinear_constraints().to_vec();
            if !colinear.iter().any(|c| {
                (c.first_line == first_id && c.second_line == second_id)
                    || (c.first_line == second_id && c.second_line == first_id)
            }) {
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                colinear.push(SpatialSketchColinearConstraint {
                    id: cid,
                    first_line: first_id,
                    second_line: second_id,
                    hidden: false,
                });
            }
            current.with_points_and_colinear_constraints(points, colinear)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    pub(in crate::owner) fn pick_spatial_draw_or_surface_tool(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        if let Some(res) = self.pick_spatial_draw_tool(document, sketch_id, ray, tol) {
            return res.map(Some);
        }
        if let Some(handled) = self.pick_spatial_face_draw_tool(document, sketch_id, ray)? {
            return Ok(Some(handled));
        }
        if let Some(handled) = self.pick_spatial_surface_tool(document, sketch_id, ray, tol)? {
            return Ok(Some(handled));
        }
        Ok(None)
    }

    pub(in crate::owner) fn pick_spatial_line_or_arc_point(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        if self.create_features.spatial_sketch.line.point.active {
            return self
                .place_spatial_point(document, sketch_id, ray, tol)
                .map(Some);
        }
        let st = &self.create_features.spatial_sketch.line;
        let (snap, infer, plane_index, triad_origin) = (
            st.snap_object,
            st.infer_constraints,
            st.plane_index,
            st.triad_origin,
        );
        let resolved = {
            let session = self.workspace_session(document)?;
            let eval = self.part_scenes.current(session).ok();
            let planes =
                eval.map(|e| e as &dyn oblikovati_model::document_sketch::SketchPlaneResolver);
            super::pick::resolve_line_pick(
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
        if self.create_features.spatial_sketch.line.spline.active {
            return Ok(Some(self.place_spatial_spline_point(&resolved)));
        }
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
