// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Coincident constraint tool, Fix constraint, and free-point overlays.
use super::line::SpatialLineToolState;
use super::pick::ray_distance_to_point;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchCoincident, project_point_onto_supporting_line},
};
use oblikovati_viewport::ViewportDatumAxis;

pub(in crate::owner) const COINCIDENT_FIRST_PROMPT: &str =
    "Select sketch geometry to be constrained";
pub(in crate::owner) const COINCIDENT_SECOND_PROMPT: &str = "Select geometry to constrain to";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::owner) enum SpatialCoincidentTarget {
    Point(SketchEntityId),
    Line(SketchEntityId),
}

#[derive(Default)]
pub(in crate::owner) struct SpatialCoincidentToolState {
    pub active: bool,
    pub first: Option<SpatialCoincidentTarget>,
}

impl SpatialCoincidentToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.first.is_some() {
            COINCIDENT_SECOND_PROMPT
        } else {
            COINCIDENT_FIRST_PROMPT
        })
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_coincident(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
        st.coincident.active = true;
        st.coincident.first = None;
        st.colinear.reset_for_sketch();
        st.equal.reset_for_sketch();
        st.parallel.reset_for_sketch();
        st.perpendicular.reset_for_sketch();
        st.tangent.reset_for_sketch();
        st.fix.reset_tool();
        true
    }

    pub(in crate::owner) fn pick_spatial_coincident(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some(target) = self.query_spatial_sketch(document, sketch_id, |s| {
            pick_coincident_target(s, ray, tol)
        })?
        else {
            return Ok(false);
        };
        let Some(first) = self.create_features.spatial_sketch.line.coincident.first else {
            self.create_features.spatial_sketch.line.coincident.first = Some(target);
            return Ok(true);
        };
        self.apply_spatial_coincident_pair(document, sketch_id, first, target)?;
        self.create_features.spatial_sketch.line.coincident.first = None;
        Ok(true)
    }

    fn apply_spatial_coincident_pair(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        first: SpatialCoincidentTarget,
        second: SpatialCoincidentTarget,
    ) -> Result<(), String> {
        use SpatialCoincidentTarget::{Line, Point};
        let move_op = match (first, second) {
            (Point(p1), Point(p2)) if p1 != p2 => Some((p1, p2, true)),
            (Point(pt_id), Line(line_id)) | (Line(line_id), Point(pt_id)) => {
                Some((pt_id, line_id, false))
            }
            _ => None,
        };
        let Some((pt_id, target_id, is_point_pair)) = move_op else {
            return Ok(());
        };
        self.update_spatial_sketch(document, sketch_id, "3D Coincident", |current, ids| {
            let new_pos = if is_point_pair {
                current
                    .point(target_id)
                    .ok_or_else(|| format!("point {target_id:?}: not found"))?
                    .position
            } else {
                let pt_pos = current
                    .point(pt_id)
                    .ok_or_else(|| format!("point {pt_id:?}: not found"))?
                    .position;
                let line = current
                    .line(target_id)
                    .ok_or_else(|| format!("line {target_id:?}: not found"))?;
                let (a, b) = current
                    .line_endpoints(line)
                    .ok_or_else(|| format!("line {target_id:?}: missing endpoints"))?;
                project_point_onto_supporting_line(pt_pos, a, b)?
            };
            let mut points = current.points().to_vec();
            super::shared::update_point_position(&mut points, pt_id, new_pos);
            let mut constraints = current.constraints().to_vec();
            let exists = constraints.iter().any(|c| {
                (c.point == pt_id && c.curve == target_id)
                    || (is_point_pair && c.point == target_id && c.curve == pt_id)
            });
            if !exists {
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                constraints.push(SpatialSketchCoincident {
                    id: cid,
                    point: pt_id,
                    curve: target_id,
                    hidden: false,
                    external_sketch: None,
                });
            }
            let lines = current.lines().to_vec();
            let annotations = current.length_annotations().to_vec();
            current.with_lines_and_constraints(points, lines, constraints, annotations)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    pub(in crate::owner) fn apply_spatial_fix_to_selected(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let st = &self.create_features.spatial_sketch.line;
        let entity = st
            .selected_line
            .filter(|(sid, _)| *sid == sketch_id)
            .map(|(_, id)| id)
            .or_else(|| {
                st.arc
                    .selected_point
                    .filter(|(sid, _)| *sid == sketch_id)
                    .map(|(_, id)| id)
            });
        let Some(entity_id) = entity else {
            return Ok(false);
        };
        self.apply_spatial_fix_entity(document, sketch_id, entity_id)?;
        Ok(true)
    }
}

fn pick_coincident_target(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SpatialCoincidentTarget> {
    let point_tol = tol.min(0.32);
    if let Some(pt) = spatial
        .points()
        .iter()
        .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
    {
        return Some(SpatialCoincidentTarget::Point(pt.id));
    }
    if let Some(line) = spatial.lines().iter().find(|line| {
        spatial
            .line_endpoints(line)
            .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
    }) {
        return Some(SpatialCoincidentTarget::Line(line.id));
    }
    None
}

pub(in crate::owner) fn append_free_points_and_fix_glyphs(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
    active_spatial: Option<DocumentSketchId>,
) {
    for pt in sketch.points() {
        let on_line = sketch
            .lines()
            .iter()
            .any(|l| l.endpoints[0] == pt.id || l.endpoints[1] == pt.id);
        let on_arc = sketch
            .arcs()
            .iter()
            .any(|a| a.center == pt.id || a.start == pt.id || a.end == pt.id);
        let on_spline = sketch
            .splines()
            .iter()
            .any(|s| s.control_vertices.contains(&pt.id));
        if on_line || on_arc || on_spline {
            continue;
        }
        let pkey = (sketch.id(), pt.id);
        let selected = state.arc.selected_point == Some(pkey);
        let hovered = !selected && state.arc.hovered_point == Some(pkey);
        let color = super::fix::spatial_free_point_color(sketch, pt.id, selected, hovered);
        super::point::append_free_point_marker(
            axes,
            pt.position,
            sketch.is_center_point(pt.id),
            color,
            selected,
        );
    }
    super::fix::append_fix_lock_glyphs(axes, sketch, state, active_spatial);
}

#[cfg(any(test, all(feature = "test-support", target_os = "linux")))]
#[allow(dead_code)]
pub(in crate::owner) fn fix_glyph_position(
    sketch: &SpatialSketch,
    fix: &oblikovati_model::spatial_sketch::SpatialSketchFixConstraint,
) -> Option<[f64; 3]> {
    if let Some(line) = sketch.line(fix.entity)
        && let Some((a, b)) = sketch.line_endpoints(line)
    {
        return Some([
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5 + 0.28,
            (a[2] + b[2]) * 0.5,
        ]);
    }
    sketch.point(fix.entity).map(|p| p.position)
}

pub(in crate::owner) struct GuiSpatialAnnotations {
    pub length: Vec<([i32; 2], String)>,
    pub bend: Vec<([i32; 2], String, bool)>,
}

pub(in crate::owner) fn gui_spatial_annotations(
    sketch_id: DocumentSketchId,
    spatial_snap: Option<&SpatialSketch>,
    selected_bend_annotation: Option<(DocumentSketchId, SketchEntityId)>,
) -> GuiSpatialAnnotations {
    let Some(sketch) = spatial_snap else {
        return GuiSpatialAnnotations {
            length: Vec::new(),
            bend: Vec::new(),
        };
    };
    let length = sketch
        .length_annotations()
        .iter()
        .map(|ann| ([0, 0], format_clean(ann.value_mm)))
        .collect();
    let bend = sketch
        .radius_annotations()
        .iter()
        .map(|ann| {
            let sel = selected_bend_annotation == Some((sketch_id, ann.id));
            ([0, 0], ann.display_label(), sel)
        })
        .collect();
    GuiSpatialAnnotations { length, bend }
}
