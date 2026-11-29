// SPDX-License-Identifier: GPL-2.0-only
//! Ready-mode picking, right-click hover/selection, and constraint hiding for 3D Sketches.
use super::pick::{point_distance_to_segment, ray_distance_to_point};
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    spatial_sketch::{SpatialSketch, SpatialSketchArc},
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn hide_selected_spatial_constraint(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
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

    pub(in crate::owner) fn pick_spatial_ready_mode(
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
        let sketch_name = spatial.name().unwrap_or("3D Sketch").to_owned();
        let point_tol = tol.min(0.28);
        let hit_point = spatial
            .points()
            .iter()
            .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
            .map(|pt| (pt.id, pt.position));
        let hit_arc = spatial
            .arcs()
            .iter()
            .find_map(|arc| ray_hits_arc(ray, spatial, arc, tol).map(|pos| (arc.id, pos)));
        let hit_line = spatial
            .lines()
            .iter()
            .find(|line| {
                spatial
                    .line_endpoints(line)
                    .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
            })
            .map(|l| l.id);
        let st = &mut self.create_features.spatial_sketch.line;
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.arc.clear_selection();
        st.candidates.clear();
        if let Some((pid, pos)) = hit_point {
            st.arc.selected_point = Some((sketch_id, pid));
            st.arc.last_pick_pos = Some(pos);
            st.pick_cue = Some(format!("1. Point ({sketch_name})"));
            return Ok(Some(true));
        }
        if let Some((aid, pos)) = hit_arc {
            st.arc.selected_arc = Some((sketch_id, aid));
            st.arc.last_pick_pos = Some(pos);
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some(lid) = hit_line {
            st.selected_line = Some((sketch_id, lid));
            st.reposition_preview = true;
            st.pick_cue = None;
            return Ok(Some(true));
        }
        st.pick_cue = None;
        Ok(Some(true))
    }

    pub(in crate::owner) fn context_click_spatial_sketch(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        if self.create_features.spatial_sketch.line.tool_active() {
            return Ok(false);
        }
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(false);
        };
        let tol = tolerance.unwrap_or(0.35).max(0.25);
        let point_tol = tol.min(0.28);
        let hit_point = spatial
            .points()
            .iter()
            .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
            .map(|pt| (pt.id, pt.position));
        let hit_arc = spatial
            .arcs()
            .iter()
            .find_map(|arc| ray_hits_arc(ray, spatial, arc, tol).map(|pos| (arc.id, pos)));
        let hit_line_id = spatial
            .lines()
            .iter()
            .find(|line| {
                spatial
                    .line_endpoints(line)
                    .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
            })
            .map(|l| l.id);
        let overlap_pos = hit_point.and_then(|(_, pt_pos)| {
            let on_arc = spatial
                .arcs()
                .iter()
                .any(|arc| point_distance_to_arc(pt_pos, spatial, arc) <= tol);
            let on_line = spatial.lines().iter().any(|line| {
                spatial
                    .line_endpoints(line)
                    .is_some_and(|(a, b)| point_distance_to_segment(pt_pos, a, b) <= tol)
            });
            (on_arc || on_line).then_some(pt_pos)
        });
        let st = &mut self.create_features.spatial_sketch.line;
        st.arc.context_overlap_pos = overlap_pos;
        let has_selection = st.selected_line.is_some()
            || st.selected_constraint.is_some()
            || st.arc.selected_arc.is_some()
            || st.arc.selected_point.is_some();
        if has_selection {
            st.arc.hovered_arc = None;
            st.arc.hovered_point = None;
            if let Some((aid, _)) = hit_arc
                && hit_point.is_none()
                && st.arc.selected_arc != Some((sketch_id, aid))
            {
                st.arc.hovered_arc = Some((sketch_id, aid));
            } else if let Some((pid, _)) = hit_point
                && st.arc.selected_point != Some((sketch_id, pid))
            {
                st.arc.hovered_point = Some((sketch_id, pid));
            }
            return Ok(true);
        }
        if let Some((pid, pos)) = hit_point {
            st.arc.selected_point = Some((sketch_id, pid));
            st.arc.last_pick_pos = Some(pos);
        } else if let Some((aid, pos)) = hit_arc {
            st.arc.selected_arc = Some((sketch_id, aid));
            st.arc.last_pick_pos = Some(pos);
        } else if let Some(lid) = hit_line_id {
            st.selected_line = Some((sketch_id, lid));
        }
        Ok(true)
    }
}

pub(in crate::owner) fn ray_hits_arc(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    arc: &SpatialSketchArc,
    tol: f64,
) -> Option<[f64; 3]> {
    let (center, start, _) = sketch.arc_points(arc)?;
    let pts = arc.sample_points(center, start, 24);
    for seg in pts.windows(2) {
        if super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn point_distance_to_arc(
    p: [f64; 3],
    sketch: &SpatialSketch,
    arc: &SpatialSketchArc,
) -> f64 {
    let Some((center, start, _)) = sketch.arc_points(arc) else {
        return f64::INFINITY;
    };
    let pts = arc.sample_points(center, start, 24);
    pts.windows(2)
        .map(|seg| point_distance_to_segment(p, seg[0], seg[1]))
        .fold(f64::INFINITY, f64::min)
}
