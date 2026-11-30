// SPDX-License-Identifier: GPL-2.0-only
//! Ready-mode picking, right-click hover/selection, and constraint hiding for 3D Sketches.
use super::bend::{ray_hits_axis_constraint, ray_hits_bend_annotation};
use super::pick::{point_distance_to_segment, ray_distance_to_point};
use super::spline::ray_hits_spline;
use super::*;
use oblikovati_model::document_sketch::DocumentSketchId;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn apply_spatial_candidate(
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
        if !self.create_features.spatial_sketch.line.tool_active() {
            let st = &mut self.create_features.spatial_sketch.line;
            st.selected_line = None;
            st.reposition_preview = false;
            st.selected_constraint = None;
            st.arc.clear_selection();
            st.bend.clear_selection();
            st.equation_curve.clear_selection();
            st.spline.clear_selection();
            if let Some(cid) = entry.constraint_id {
                st.selected_constraint = Some((entry.sketch_id, cid));
            } else if let Some(pid) = entry.point_id {
                st.arc.selected_point = Some((entry.sketch_id, pid));
            } else if let Some(spid) = entry.spline_id {
                st.spline.selected_spline = Some((entry.sketch_id, spid));
            } else if let Some((spid, seg_idx)) = entry.spline_polygon_segment {
                st.spline.selected_polygon_segment = Some((entry.sketch_id, spid, seg_idx));
            } else if let Some(aid) = entry.arc_id {
                st.arc.selected_arc = Some((entry.sketch_id, aid));
            } else if let Some(eid) = entry.equation_curve_id {
                st.equation_curve.selected_curve = Some((entry.sketch_id, eid));
            } else if let Some(lid) = entry.line_id {
                st.selected_line = Some((entry.sketch_id, lid));
            }
            return Ok(true);
        }
        let existing_pt = (entry.sketch_id == sketch_id)
            .then_some(entry.point_id)
            .flatten();
        if self.create_features.spatial_sketch.line.arc.mode.is_some() {
            return self.place_spatial_arc_point(
                document,
                sketch_id,
                entry.position,
                existing_pt,
                None,
            );
        }
        self.place_spatial_line_point(document, sketch_id, entry.position, existing_pt, None, None)
    }

    pub(in crate::owner) fn hide_selected_spatial_constraint(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        if let Some((sketch_id, endpoint_id)) = st.spline.selected_handle_constraint {
            let st_mut = &mut self.create_features.spatial_sketch.line.spline;
            if let Some(h) = st_mut
                .active_handles
                .iter_mut()
                .find(|h| h.sketch_id == sketch_id && h.endpoint_id == endpoint_id)
            {
                h.hidden_constraint = true;
            }
            st_mut.selected_handle_constraint = None;
            return Ok(true);
        }
        if let Some((sketch_id, axis_id)) = st.bend.selected_axis_constraint {
            self.files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Hide Constraint", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let mut axis_constraints = current.axis_constraints().to_vec();
                    if let Some(slot) = axis_constraints.iter_mut().find(|c| c.id == axis_id) {
                        slot.hidden = true;
                    }
                    let updated = current.with_axis_constraints(axis_constraints)?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .bend
                .selected_axis_constraint = None;
            return Ok(true);
        }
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
        let show_constraints = self.create_features.spatial_sketch.line.show_constraints;
        let hit_rad = spatial
            .radius_annotations()
            .iter()
            .find_map(|ann| ray_hits_bend_annotation(ray, spatial, ann, tol).map(|_| ann.id));
        let hit_axis = show_constraints.then(|| {
            spatial
                .axis_constraints()
                .iter()
                .find(|axis| ray_hits_axis_constraint(ray, spatial, axis, tol))
                .map(|axis| axis.id)
        });
        let hit_axis = hit_axis.flatten();
        let hit_handle_constraint = super::spline::ops::ray_hits_handle_constraint_glyph(
            ray,
            spatial,
            &self
                .create_features
                .spatial_sketch
                .line
                .spline
                .active_handles,
            show_constraints,
            tol,
        );
        let hit_handle = super::spline::ops::ray_hits_spline_handle(
            ray,
            spatial,
            &self
                .create_features
                .spatial_sketch
                .line
                .spline
                .active_handles,
            tol,
        );
        let point_tol = tol.min(0.28);
        let hit_point = spatial
            .points()
            .iter()
            .filter(|pt| !spatial.is_hidden_spline_interior_vertex(pt.id))
            .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
            .map(|pt| (pt.id, pt.position));
        let hit_arc = spatial
            .arcs()
            .iter()
            .find_map(|arc| ray_hits_arc(ray, spatial, arc, tol).map(|pos| (arc.id, pos)));
        let hit_spline = spatial
            .splines()
            .iter()
            .find_map(|sp| ray_hits_spline(ray, spatial, sp, tol).map(|pos| (sp.id, pos)));
        let hit_polygon_seg = spatial.splines().iter().find_map(|sp| {
            super::spline::ops::ray_hits_spline_polygon_segment(ray, spatial, sp, tol)
                .map(|(seg_idx, _)| (sp.id, seg_idx))
        });
        let hit_curve_on_face = spatial.curves_on_face().iter().find_map(|c| {
            super::line::curve_on_face::ray_hits_curve_on_face(ray, spatial, c, tol)
                .map(|pos| (c.id, pos))
        });
        let hit_included_curve = spatial.included_curves().iter().find_map(|c| {
            super::line::include_geometry::ray_hits_included_curve(ray, spatial, c, tol)
                .map(|pos| (c.id, pos))
        });
        let hit_equation_curve = spatial.equation_curves().iter().find_map(|c| {
            super::line::equation_curve::ray_hits_equation_curve(ray, c, tol).map(|pos| (c.id, pos))
        });
        let hit_line = spatial
            .lines()
            .iter()
            .find(|line| {
                spatial
                    .line_endpoints(line)
                    .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
            })
            .map(|l| (l.id, spatial.is_entity_fixed(l.id)));
        let st = &mut self.create_features.spatial_sketch.line;
        st.last_pick_ray = Some(ray);
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.arc.clear_selection();
        st.bend.clear_selection();
        st.spline.clear_selection();
        st.curve_on_face.clear_selection();
        st.include_geometry.clear_selection();
        st.equation_curve.clear_selection();
        st.candidates.clear();
        if let Some(ann_id) = hit_rad {
            st.bend.selected_annotation = Some((sketch_id, ann_id));
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some(axis_id) = hit_axis {
            st.bend.selected_axis_constraint = Some((sketch_id, axis_id));
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some(handle_key) = hit_handle_constraint {
            st.spline.selected_handle_constraint = Some(handle_key);
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some((pid, pos)) = hit_point {
            st.arc.selected_point = Some((sketch_id, pid));
            st.arc.last_pick_pos = Some(pos);
            st.pick_cue = Some(format!("1. Point ({sketch_name})"));
            return Ok(Some(true));
        }
        if let Some(handle_key) = hit_handle {
            st.spline.selected_handle = Some(handle_key);
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some((aid, pos)) = hit_arc {
            st.arc.selected_arc = Some((sketch_id, aid));
            st.arc.last_pick_pos = Some(pos);
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some((spid, _)) = hit_spline {
            st.spline.selected_spline = Some((sketch_id, spid));
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some((spid, seg_idx)) = hit_polygon_seg {
            st.spline.selected_polygon_segment = Some((sketch_id, spid, seg_idx));
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some((cid, _)) = hit_curve_on_face {
            st.curve_on_face.selected_curve = Some((sketch_id, cid));
            st.pick_cue = Some(format!("1. Curve ({sketch_name})"));
            return Ok(Some(true));
        }
        if let Some((cid, _)) = hit_included_curve {
            st.include_geometry.selected_curve = Some((sketch_id, cid));
            st.pick_cue = Some(format!("1. Curve ({sketch_name})"));
            return Ok(Some(true));
        }
        if let Some((eid, pos)) = hit_equation_curve {
            st.equation_curve.selected_curve = Some((sketch_id, eid));
            st.arc.last_pick_pos = Some(pos);
            st.pick_cue = None;
            return Ok(Some(true));
        }
        if let Some((lid, fixed)) = hit_line {
            st.selected_line = Some((sketch_id, lid));
            st.reposition_preview = !fixed;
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
        let show_constraints = self.create_features.spatial_sketch.line.show_constraints;
        let hit_rad = spatial.radius_annotations().iter().find_map(|ann| {
            ray_hits_bend_annotation(ray, spatial, ann, tol).map(|is_text| (ann.id, is_text))
        });
        let hit_axis = show_constraints
            .then(|| {
                spatial
                    .axis_constraints()
                    .iter()
                    .find(|axis| ray_hits_axis_constraint(ray, spatial, axis, tol))
                    .map(|axis| axis.id)
            })
            .flatten();
        let handles = &self
            .create_features
            .spatial_sketch
            .line
            .spline
            .active_handles;
        let hit_handle_constraint = super::spline::ops::ray_hits_handle_constraint_glyph(
            ray,
            spatial,
            handles,
            show_constraints,
            tol,
        );
        let hit_handle = super::spline::ops::ray_hits_spline_handle(ray, spatial, handles, tol);
        let point_tol = tol.min(0.28);
        let hit_point = spatial
            .points()
            .iter()
            .filter(|pt| !spatial.is_hidden_spline_interior_vertex(pt.id))
            .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
            .map(|pt| (pt.id, pt.position));
        let hit_arc = spatial
            .arcs()
            .iter()
            .find_map(|arc| ray_hits_arc(ray, spatial, arc, tol).map(|pos| (arc.id, pos)));
        let hit_spline = spatial
            .splines()
            .iter()
            .find_map(|sp| ray_hits_spline(ray, spatial, sp, tol).map(|pos| (sp.id, pos)));
        let hit_polygon_seg = spatial.splines().iter().find_map(|sp| {
            super::spline::ops::ray_hits_spline_polygon_segment(ray, spatial, sp, tol)
                .map(|(seg_idx, _)| (sp.id, seg_idx))
        });
        let hit_included_curve = spatial.included_curves().iter().find_map(|c| {
            super::line::include_geometry::ray_hits_included_curve(ray, spatial, c, tol)
                .map(|pos| (c.id, pos))
        });
        let hit_equation_curve = spatial.equation_curves().iter().find_map(|c| {
            super::line::equation_curve::ray_hits_equation_curve(ray, c, tol).map(|pos| (c.id, pos))
        });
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
            let on_spline = spatial
                .splines()
                .iter()
                .any(|sp| super::spline::ops::point_distance_to_spline(pt_pos, spatial, sp) <= tol);
            let on_line = spatial.lines().iter().any(|line| {
                spatial
                    .line_endpoints(line)
                    .is_some_and(|(a, b)| point_distance_to_segment(pt_pos, a, b) <= tol)
            });
            (on_arc || on_spline || on_line).then_some(pt_pos)
        });
        let st = &mut self.create_features.spatial_sketch.line;
        st.arc.context_overlap_pos = overlap_pos;
        if let Some((ann_id, is_text)) = hit_rad {
            st.selected_line = None;
            st.selected_constraint = None;
            st.arc.clear_selection();
            st.bend.clear_selection();
            st.spline.clear_selection();
            st.bend.selected_annotation = Some((sketch_id, ann_id));
            st.reposition_preview = is_text;
            return Ok(true);
        }
        if st.has_ready_selection() {
            st.spline.construction_just_enabled = false;
            (st.arc.hovered_arc, st.arc.hovered_point) = (None, None);
            st.spline.clear_hover();
            if let Some(id) =
                hit_axis.filter(|id| st.bend.selected_axis_constraint != Some((sketch_id, *id)))
            {
                st.spline.hovered_axis_constraint = Some((sketch_id, id));
            } else if let Some(k) =
                hit_handle_constraint.filter(|k| st.spline.selected_handle_constraint != Some(*k))
            {
                st.spline.hovered_handle_constraint = Some(k);
            } else if let Some((id, _)) = hit_spline.filter(|(id, _)| {
                hit_point.is_none() && st.spline.selected_spline != Some((sketch_id, *id))
            }) {
                st.spline.hovered_spline = Some((sketch_id, id));
            } else if let Some((id, _)) = hit_arc.filter(|(id, _)| {
                hit_point.is_none() && st.arc.selected_arc != Some((sketch_id, *id))
            }) {
                st.arc.hovered_arc = Some((sketch_id, id));
            } else if let Some((id, _)) =
                hit_point.filter(|(id, _)| st.arc.selected_point != Some((sketch_id, *id)))
            {
                st.arc.hovered_point = Some((sketch_id, id));
            }
            return Ok(true);
        }
        if let Some(axis_id) = hit_axis {
            st.bend.selected_axis_constraint = Some((sketch_id, axis_id));
        } else if let Some(hkey) = hit_handle_constraint {
            st.spline.selected_handle_constraint = Some(hkey);
        } else if let Some((pid, pos)) = hit_point {
            st.arc.selected_point = Some((sketch_id, pid));
            st.arc.last_pick_pos = Some(pos);
        } else if let Some(hkey) = hit_handle {
            st.spline.selected_handle = Some(hkey);
        } else if let Some((aid, pos)) = hit_arc {
            st.arc.selected_arc = Some((sketch_id, aid));
            st.arc.last_pick_pos = Some(pos);
        } else if let Some((spid, _)) = hit_spline {
            st.spline.selected_spline = Some((sketch_id, spid));
        } else if let Some((spid, seg_idx)) = hit_polygon_seg {
            st.spline.selected_polygon_segment = Some((sketch_id, spid, seg_idx));
        } else if let Some((cid, _)) = hit_included_curve {
            st.include_geometry.selected_curve = Some((sketch_id, cid));
        } else if let Some((eid, pos)) = hit_equation_curve {
            st.equation_curve.selected_curve = Some((sketch_id, eid));
            st.arc.last_pick_pos = Some(pos);
        } else if let Some(lid) = hit_line_id {
            st.selected_line = Some((sketch_id, lid));
        }
        Ok(true)
    }
}

pub(in crate::owner) use super::pick::{point_distance_to_arc, ray_hits_arc};
