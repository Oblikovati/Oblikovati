// SPDX-License-Identifier: GPL-2.0-only
//! Ready-mode picking, right-click hover/selection, and constraint hiding for 3D Sketches.
use super::bend::{ray_hits_axis_constraint, ray_hits_bend_annotation};
use super::pick::{point_distance_to_segment, ray_distance_to_point};
use super::spline::ray_hits_spline;
use oblikovati_gui::GuiSpatialPlanarSelectionKind;
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlaneResolver},
    history::DocumentSnapshot,
    sketch::SketchEntityId,
    spatial_sketch::SpatialSketch,
};

type OtherSketchHit = (DocumentSketchId, SketchEntityId, bool, [f64; 3], String);
type ReadyHitProbe = (
    ReadyRayHits,
    String,
    Option<OtherSketchHit>,
    Option<[f64; 3]>,
);

struct ReadyRayHits {
    rad: Option<(SketchEntityId, bool)>,
    dim: Option<SketchEntityId>,
    axis: Option<SketchEntityId>,
    handle_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    handle: Option<(DocumentSketchId, SketchEntityId)>,
    point: Option<(SketchEntityId, [f64; 3])>,
    arc: Option<(SketchEntityId, [f64; 3])>,
    spline: Option<(SketchEntityId, [f64; 3])>,
    polygon_seg: Option<(SketchEntityId, usize)>,
    curve_on_face: Option<(SketchEntityId, [f64; 3])>,
    included_curve: Option<(SketchEntityId, [f64; 3])>,
    equation_curve: Option<(SketchEntityId, [f64; 3])>,
    helix: super::helix::HelixRayHits,
    line: Option<(SketchEntityId, bool)>,
    planar: Option<(DocumentSketchId, u64, GuiSpatialPlanarSelectionKind, String)>,
}

fn collect_ready_hits(
    snapshot: &DocumentSnapshot,
    planes: Option<&dyn SketchPlaneResolver>,
    spatial: &SpatialSketch,
    handles: &[super::spline::ActiveSpatialSplineHandle],
    show_constraints: bool,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> ReadyRayHits {
    let rad = spatial.radius_annotations().iter().find_map(|ann| {
        ray_hits_bend_annotation(ray, spatial, ann, tol).map(|is_text| (ann.id, is_text))
    });
    let dim = super::planar_pick::first_spatial_dimension_hit(ray, spatial, tol);
    let axis = show_constraints
        .then(|| {
            spatial
                .axis_constraints()
                .iter()
                .find(|axis| ray_hits_axis_constraint(ray, spatial, axis, tol))
                .map(|axis| axis.id)
        })
        .flatten();
    let handle_constraint = super::spline::ops::ray_hits_handle_constraint_glyph(
        ray,
        spatial,
        handles,
        show_constraints,
        tol,
    );
    let handle = super::spline::ops::ray_hits_spline_handle(ray, spatial, handles, tol);
    let point_tol = tol.min(0.28);
    let point = spatial
        .points()
        .iter()
        .filter(|pt| !spatial.is_hidden_spline_interior_vertex(pt.id))
        .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
        .map(|pt| (pt.id, pt.position));
    let arc = spatial
        .arcs()
        .iter()
        .find_map(|arc| ray_hits_arc(ray, spatial, arc, tol).map(|pos| (arc.id, pos)));
    let spline = spatial
        .splines()
        .iter()
        .find_map(|sp| ray_hits_spline(ray, spatial, sp, tol).map(|pos| (sp.id, pos)));
    let polygon_seg = spatial.splines().iter().find_map(|sp| {
        super::spline::ops::ray_hits_spline_polygon_segment(ray, spatial, sp, tol)
            .map(|(seg_idx, _)| (sp.id, seg_idx))
    });
    let curve_on_face = spatial.curves_on_face().iter().find_map(|c| {
        super::line::curve_on_face::ray_hits_curve_on_face(ray, spatial, c, tol)
            .map(|pos| (c.id, pos))
    });
    let included_curve = spatial.included_curves().iter().find_map(|c| {
        super::line::include_geometry::ray_hits_included_curve(ray, spatial, c, tol)
            .map(|pos| (c.id, pos))
    });
    let equation_curve = spatial.equation_curves().iter().find_map(|c| {
        super::line::equation_curve::ray_hits_equation_curve(ray, c, tol).map(|pos| (c.id, pos))
    });
    let helix = super::helix::find_helix_ray_hits(spatial, ray, tol);
    let line = spatial
        .lines()
        .iter()
        .find(|line| {
            spatial
                .line_endpoints(line)
                .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
        })
        .map(|l| (l.id, spatial.is_entity_fixed(l.id)));
    let planar = super::planar_pick::pick_visible_planar_entity(snapshot, planes, ray, tol);
    ReadyRayHits {
        rad,
        dim,
        axis,
        handle_constraint,
        handle,
        point,
        arc,
        spline,
        polygon_seg,
        curve_on_face,
        included_curve,
        equation_curve,
        helix,
        line,
        planar,
    }
}

impl_desktop_owner! {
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
            let is_planar = self
                .files
                .workspace()
                .session(document)
                .ok()
                .is_some_and(|s| s.snapshot().sketches.get(entry.sketch_id).is_ok());
            let st = &mut self.create_features.spatial_sketch.line;
            st.clear_all_selections();
            if let Some(did) = entry.dimension_id {
                st.dimension.selected_dimension = Some((entry.sketch_id, did));
            } else if let Some(cid) = entry.constraint_id {
                st.selected_constraint = Some((entry.sketch_id, cid));
            } else if let Some(pid) = entry.point_id {
                if is_planar {
                    st.planar_selection =
                        Some((entry.sketch_id, pid.0, GuiSpatialPlanarSelectionKind::Point));
                } else {
                    st.arc.selected_point = Some((entry.sketch_id, pid));
                }
            } else if let Some(spid) = entry.spline_id {
                st.spline.selected_spline = Some((entry.sketch_id, spid));
            } else if let Some((spid, seg_idx)) = entry.spline_polygon_segment {
                st.spline.selected_polygon_segment = Some((entry.sketch_id, spid, seg_idx));
            } else if let Some(aid) = entry.arc_id {
                st.arc.selected_arc = Some((entry.sketch_id, aid));
            } else if let Some(eid) = entry.equation_curve_id {
                st.equation_curve.selected_curve = Some((entry.sketch_id, eid));
            } else if let Some(hid) = entry.helix_id {
                st.helix.selected_helix = Some((entry.sketch_id, hid));
                self.create_features.spatial_sketch.context_helix =
                    Some((document, entry.sketch_id, hid));
            } else if let Some(hid) = entry.helix_axis_id {
                st.helix.selected_helix_axis = Some((entry.sketch_id, hid));
                self.create_features.spatial_sketch.context_helix = None;
            } else if let Some(lid) = entry.line_id {
                if is_planar {
                    st.planar_selection =
                        Some((entry.sketch_id, lid.0, GuiSpatialPlanarSelectionKind::Line));
                } else {
                    st.selected_line = Some((entry.sketch_id, lid));
                }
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

    pub(in crate::owner) fn pick_spatial_ready_mode(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        let Some((hits, sketch_name, hit_other_3d, overlap_pos)) =
            self.probe_spatial_ready_hits(document, sketch_id, ray, tol, true, true)?
        else {
            return Ok(Some(false));
        };
        self.create_features.spatial_sketch.part_overlap.clear();
        let st = &mut self.create_features.spatial_sketch.line;
        st.last_pick_ray = Some(ray);
        st.clear_all_selections();
        st.arc.context_overlap_pos = overlap_pos;
        st.pick_cue = None;
        if let Some(hid) = hits.helix.diameter {
            st.helix.selected_helix_diameter = Some((sketch_id, hid));
        } else if let Some((ann_id, _)) = hits.rad {
            st.bend.selected_annotation = Some((sketch_id, ann_id));
        } else if apply_ready_hit_selection(
            &mut self.create_features.spatial_sketch,
            document,
            sketch_id,
            &hits,
            Some(&sketch_name),
        ) {
        } else if let Some((sid, eid, is_pt, pos, cue)) = hit_other_3d {
            let st = &mut self.create_features.spatial_sketch.line;
            if is_pt {
                st.arc.selected_point = Some((sid, eid));
                st.arc.last_pick_pos = Some(pos);
            } else {
                st.selected_line = Some((sid, eid));
            }
            st.pick_cue = Some(cue);
        } else if let Some((sid, eid, kind, cue)) = hits.planar {
            let st = &mut self.create_features.spatial_sketch.line;
            st.planar_selection = Some((sid, eid, kind));
            st.pick_cue = Some(cue);
        }
        Ok(Some(true))
    }

    fn probe_spatial_ready_hits(
        &self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
        check_other_3d: bool,
        check_overlap: bool,
    ) -> Result<Option<ReadyHitProbe>, String> {
        let session = self.workspace_session(document)?;
        let eval = self.part_scenes.current(session).ok();
        let planes =
            eval.map(|e| e as &dyn oblikovati_model::document_sketch::SketchPlaneResolver);
        let snapshot = session.snapshot();
        let Some(spatial) = snapshot.sketches.spatial(sketch_id) else {
            return Ok(None);
        };
        let sketch_name = spatial.name().unwrap_or("3D Sketch").to_owned();
        let show_constraints = self.create_features.spatial_sketch.line.show_constraints;
        let handles = &self
            .create_features
            .spatial_sketch
            .line
            .spline
            .active_handles;
        let hits = collect_ready_hits(
            snapshot,
            planes,
            spatial,
            handles,
            show_constraints,
            ray,
            tol,
        );
        let hit_other_3d = check_other_3d
            .then(|| {
                super::lifecycle::pick_other_spatial_sketch_entity(snapshot, sketch_id, ray, tol)
            })
            .flatten();
        let overlap_pos = check_overlap
            .then(|| {
                hits.point
                    .and_then(|(_, pt_pos)| {
                        let on_arc = spatial
                            .arcs()
                            .iter()
                            .any(|arc| point_distance_to_arc(pt_pos, spatial, arc) <= tol);
                        let on_spline = spatial.splines().iter().any(|sp| {
                            super::spline::ops::point_distance_to_spline(pt_pos, spatial, sp) <= tol
                        });
                        let on_line = spatial.lines().iter().any(|line| {
                            spatial
                                .line_endpoints(line)
                                .is_some_and(|(a, b)| point_distance_to_segment(pt_pos, a, b) <= tol)
                        });
                        let on_eq = spatial.equation_curves().iter().any(|c| {
                            super::line::equation_curve::point_distance_to_equation_curve(
                                pt_pos, c,
                            ) <= tol
                        });
                        (on_arc || on_spline || on_line || on_eq).then_some(pt_pos)
                    })
                    .or_else(|| {
                        hits.equation_curve
                            .filter(|_| hits.planar.is_some())
                            .map(|(_, pos)| pos)
                    })
            })
            .flatten();
        Ok(Some((hits, sketch_name, hit_other_3d, overlap_pos)))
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
        let tol = tolerance.unwrap_or(0.35).max(0.25);
        let Some((hits, _, _, overlap_pos)) =
            self.probe_spatial_ready_hits(document, sketch_id, ray, tol, false, true)?
        else {
            return Ok(false);
        };
        let st = &mut self.create_features.spatial_sketch.line;
        st.arc.context_overlap_pos = overlap_pos;
        if let Some(hid) = hits.helix.diameter {
            st.clear_all_selections();
            st.helix.selected_helix_diameter = Some((sketch_id, hid));
            st.reposition_preview = true;
            self.create_features.spatial_sketch.context_helix = None;
            return Ok(true);
        }
        if let Some((ann_id, is_text)) = hits.rad {
            st.clear_all_selections();
            st.bend.selected_annotation = Some((sketch_id, ann_id));
            st.reposition_preview = is_text;
            return Ok(true);
        }
        if st.has_any_selection() {
            st.spline.construction_just_enabled = false;
            st.clear_hover_only();
            if let Some((hid, _)) = hits.helix.body.filter(|(hid, _)| {
                hits.point.is_none() && st.helix.selected_helix != Some((sketch_id, *hid))
            }) {
                st.helix.hovered_helix = Some((sketch_id, hid));
            } else if let Some(id) = hits
                .axis
                .filter(|id| st.bend.selected_axis_constraint != Some((sketch_id, *id)))
            {
                st.hovered_axis_constraint = Some((sketch_id, id));
                st.spline.hovered_axis_constraint = Some((sketch_id, id));
            } else if let Some(k) = hits
                .handle_constraint
                .filter(|k| st.spline.selected_handle_constraint != Some(*k))
            {
                st.spline.hovered_handle_constraint = Some(k);
            } else if let Some((id, _)) = hits.spline.filter(|(id, _)| {
                hits.point.is_none() && st.spline.selected_spline != Some((sketch_id, *id))
            }) {
                st.spline.hovered_spline = Some((sketch_id, id));
            } else if let Some((id, _)) = hits.arc.filter(|(id, _)| {
                hits.point.is_none() && st.arc.selected_arc != Some((sketch_id, *id))
            }) {
                st.arc.hovered_arc = Some((sketch_id, id));
            } else if let Some((id, _)) = hits.equation_curve.filter(|(id, _)| {
                hits.point.is_none() && st.equation_curve.selected_curve != Some((sketch_id, *id))
            }) {
                st.equation_curve.hovered_curve = Some((sketch_id, id));
            } else if let Some((id, _)) = hits
                .point
                .filter(|(id, _)| st.arc.selected_point != Some((sketch_id, *id)))
            {
                st.arc.hovered_point = Some((sketch_id, id));
            } else if let Some((lid, _)) = hits
                .line
                .filter(|(lid, _)| st.selected_line != Some((sketch_id, *lid)))
            {
                st.hovered_line = Some((sketch_id, lid));
            } else if let Some((sid, eid, kind, _)) = hits
                .planar
                .filter(|(sid, eid, kind, _)| st.planar_selection != Some((*sid, *eid, *kind)))
            {
                st.hovered_planar = Some((sid, eid, kind));
            }
            return Ok(true);
        }
        if !apply_ready_hit_selection(
            &mut self.create_features.spatial_sketch,
            document,
            sketch_id,
            &hits,
            None,
        ) && let Some((sid, eid, kind, _)) = hits.planar
        {
            self.create_features.spatial_sketch.line.planar_selection = Some((sid, eid, kind));
        }
        Ok(true)
    }
}

fn apply_ready_hit_selection(
    state: &mut super::SpatialSketchOwnerState,
    document: u64,
    sketch_id: DocumentSketchId,
    hits: &ReadyRayHits,
    cue_sketch_name: Option<&str>,
) -> bool {
    let st = &mut state.line;
    if let Some(dim_id) = hits.dim {
        st.dimension.selected_dimension = Some((sketch_id, dim_id));
    } else if let Some(axis_id) = hits.axis {
        st.bend.selected_axis_constraint = Some((sketch_id, axis_id));
    } else if let Some(hkey) = hits.handle_constraint {
        st.spline.selected_handle_constraint = Some(hkey);
    } else if let Some((pid, pos)) = hits.point {
        st.arc.selected_point = Some((sketch_id, pid));
        st.arc.last_pick_pos = Some(pos);
        if let Some(name) = cue_sketch_name {
            st.pick_cue = Some(format!("1. Point ({name})"));
        }
    } else if let Some(hkey) = hits.handle {
        st.spline.selected_handle = Some(hkey);
    } else if let Some((aid, pos)) = hits.arc {
        st.arc.selected_arc = Some((sketch_id, aid));
        st.arc.last_pick_pos = Some(pos);
    } else if let Some((spid, _)) = hits.spline {
        st.spline.selected_spline = Some((sketch_id, spid));
    } else if let Some((spid, seg_idx)) = hits.polygon_seg {
        st.spline.selected_polygon_segment = Some((sketch_id, spid, seg_idx));
    } else if let Some((cid, _)) = hits.curve_on_face.filter(|_| cue_sketch_name.is_some()) {
        st.curve_on_face.selected_curve = Some((sketch_id, cid));
        if let Some(name) = cue_sketch_name {
            st.pick_cue = Some(format!("1. Curve ({name})"));
        }
    } else if let Some((cid, _)) = hits.included_curve {
        st.include_geometry.selected_curve = Some((sketch_id, cid));
        if let Some(name) = cue_sketch_name {
            st.pick_cue = Some(format!("1. Curve ({name})"));
        }
    } else if let Some((eid, pos)) = hits.equation_curve {
        st.equation_curve.selected_curve = Some((sketch_id, eid));
        st.arc.last_pick_pos = Some(pos);
        if let Some(name) = cue_sketch_name {
            st.pick_cue = Some(format!("1. Curve ({name})"));
        }
    } else if let Some((hid, pos)) = hits.helix.body {
        st.helix.selected_helix = Some((sketch_id, hid));
        st.arc.last_pick_pos = Some(pos);
        state.context_helix = Some((document, sketch_id, hid));
    } else if let Some((hid, pos)) = hits.helix.axis {
        st.helix.selected_helix_axis = Some((sketch_id, hid));
        st.arc.last_pick_pos = Some(pos);
        state.context_helix = None;
    } else if let Some((lid, fixed)) = hits.line {
        st.selected_line = Some((sketch_id, lid));
        if cue_sketch_name.is_some() {
            st.reposition_preview = !fixed;
        }
    } else {
        return false;
    }
    true
}

pub(in crate::owner) use super::pick::{point_distance_to_arc, ray_hits_arc};
