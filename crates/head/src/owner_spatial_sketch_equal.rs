// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Equal constraint tool for straight segments and arcs.
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchEqualConstraint, resize_arc_to_radius, resize_segment_to_length,
    },
};

pub(in crate::owner) const EQUAL_FIRST_PROMPT: &str = "Select first line or arc to make equal";
pub(in crate::owner) const EQUAL_SECOND_PROMPT: &str =
    "Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::owner) enum SpatialEqualEntity {
    Line(SketchEntityId),
    Arc(SketchEntityId),
}

#[derive(Default)]
pub(in crate::owner) struct SpatialEqualToolState {
    pub active: bool,
    pub first_entity: Option<(DocumentSketchId, SpatialEqualEntity)>,
    pub from_search: bool,
    pub pending_escape_step: bool,
}

impl SpatialEqualToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first_entity = None;
        self.from_search = false;
        self.pending_escape_step = false;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.first_entity.is_some() {
            EQUAL_SECOND_PROMPT
        } else {
            EQUAL_FIRST_PROMPT
        })
    }

    pub(in crate::owner) fn is_first_line(
        &self,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
    ) -> bool {
        self.first_entity == Some((sketch_id, SpatialEqualEntity::Line(line_id)))
    }

    pub(in crate::owner) fn is_first_arc(
        &self,
        sketch_id: DocumentSketchId,
        arc_id: SketchEntityId,
    ) -> bool {
        self.first_entity == Some((sketch_id, SpatialEqualEntity::Arc(arc_id)))
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_equal(&mut self, from_search: bool) -> bool {
        let st = self.reset_spatial_tool_state();
        st.equal.active = true;
        st.equal.first_entity = None;
        st.equal.from_search = from_search;
        st.equal.pending_escape_step = false;
        true
    }

    pub(in crate::owner) fn pick_spatial_equal(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some((entity, sketch_name)) =
            self.query_spatial_sketch(document, sketch_id, |spatial| {
                let sketch_name = spatial.name().unwrap_or("3D Sketch1").to_owned();
                pick_equal_entity(spatial, ray, tol).map(|entity| (entity, sketch_name))
            })?
        else {
            return Ok(false);
        };
        let Some((first_sketch, first_entity)) =
            self.create_features.spatial_sketch.line.equal.first_entity
        else {
            let st = &mut self.create_features.spatial_sketch.line;
            st.equal.first_entity = Some((sketch_id, entity));
            st.equal.pending_escape_step = true;
            st.pick_cue = Some(format!("1. Curve ({sketch_name})"));
            return Ok(true);
        };
        if first_sketch != sketch_id || first_entity == entity {
            return Ok(true);
        }
        match (first_entity, entity) {
            (SpatialEqualEntity::Line(first_id), SpatialEqualEntity::Line(second_id)) => {
                self.apply_spatial_equal_lines(document, sketch_id, first_id, second_id)?;
            }
            (SpatialEqualEntity::Arc(first_id), SpatialEqualEntity::Arc(second_id)) => {
                self.apply_spatial_equal_arcs(document, sketch_id, first_id, second_id)?;
            }
            _ => return Ok(true),
        }
        let st = &mut self.create_features.spatial_sketch.line;
        st.equal.first_entity = None;
        st.equal.pending_escape_step = st.equal.from_search;
        st.pick_cue = None;
        Ok(true)
    }

    fn apply_spatial_equal_lines(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        first_id: SketchEntityId,
        second_id: SketchEntityId,
    ) -> Result<(), String> {
        self.update_spatial_sketch(document, sketch_id, "3D Equal", |current, ids| {
            let (ref_id, mov_id) = choose_equal_line_order(&current, first_id, second_id);
            let pair = super::shared::resolve_line_pair_endpoints(&current, ref_id, mov_id)?;
            let target_len = segment_length(pair.ref_a, pair.ref_b);
            let anchor_end = pair.mov_endpoints[1] == pair.ref_endpoints[0]
                || pair.mov_endpoints[1] == pair.ref_endpoints[1];
            let (new_a, new_b) =
                resize_segment_to_length(pair.mov_a, pair.mov_b, target_len, anchor_end)?;
            let points =
                super::shared::updated_points_for_segment(&current, pair.mov_endpoints, new_a, new_b);
            let equal = append_equal_constraint(&current, first_id, second_id, || {
                ids.allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())
            })?;
            let arcs = current.arcs().to_vec();
            current.with_points_arcs_and_equal_constraints(points, arcs, equal)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    fn apply_spatial_equal_arcs(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        first_id: SketchEntityId,
        second_id: SketchEntityId,
    ) -> Result<(), String> {
        self.update_spatial_sketch(document, sketch_id, "3D Equal", |current, ids| {
            let (ref_id, mov_id) =
                super::shared::order_by_fix_priority(&current, first_id, second_id);
            let ref_arc = current
                .arc(ref_id)
                .ok_or_else(|| format!("arc {ref_id:?}: not found"))?;
            let mov_arc = *current
                .arc(mov_id)
                .ok_or_else(|| format!("arc {mov_id:?}: not found"))?;
            let (center, start, _) = current
                .arc_points(&mov_arc)
                .ok_or_else(|| format!("arc {mov_id:?}: missing points"))?;
            let (updated_arc, new_start, new_end) =
                resize_arc_to_radius(mov_arc, center, start, ref_arc.radius)?;
            let points = super::shared::updated_points_for_segment(
                &current,
                [mov_arc.start, mov_arc.end],
                new_start,
                new_end,
            );
            let mut arcs = current.arcs().to_vec();
            if let Some(slot) = arcs.iter_mut().find(|a| a.id == mov_id) {
                *slot = updated_arc;
            }
            let equal = append_equal_constraint(&current, first_id, second_id, || {
                ids.allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())
            })?;
            current.with_points_arcs_and_equal_constraints(points, arcs, equal)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
}

fn choose_equal_line_order(
    spatial: &SpatialSketch,
    first_id: SketchEntityId,
    second_id: SketchEntityId,
) -> (SketchEntityId, SketchEntityId) {
    let rank = |id: SketchEntityId| -> u8 {
        if spatial.fix_constraints().iter().any(|f| f.entity == id) {
            2
        } else if spatial.axis_constraints().iter().any(|a| a.line == id) {
            1
        } else {
            0
        }
    };
    if rank(second_id) > rank(first_id) {
        (second_id, first_id)
    } else {
        (first_id, second_id)
    }
}

fn append_equal_constraint(
    current: &SpatialSketch,
    first_id: SketchEntityId,
    second_id: SketchEntityId,
    alloc_id: impl FnOnce() -> Result<SketchEntityId, String>,
) -> Result<Vec<SpatialSketchEqualConstraint>, String> {
    let mut equal = current.equal_constraints().to_vec();
    if !equal.iter().any(|c| {
        (c.first_entity == first_id && c.second_entity == second_id)
            || (c.first_entity == second_id && c.second_entity == first_id)
    }) {
        let cid = alloc_id()?;
        equal.push(SpatialSketchEqualConstraint {
            id: cid,
            first_entity: first_id,
            second_entity: second_id,
            hidden: false,
        });
    }
    Ok(equal)
}

fn segment_length(a: [f64; 3], b: [f64; 3]) -> f64 {
    super::pick::distance3(a, b)
}

fn pick_equal_entity(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SpatialEqualEntity> {
    if let Some(line_id) = super::shared::pick_spatial_line_by_ray(spatial, ray, tol) {
        return Some(SpatialEqualEntity::Line(line_id));
    }
    spatial.arcs().iter().find_map(|arc| {
        let (center, start, _) = spatial.arc_points(arc)?;
        let pts = arc.sample_points(center, start, 24);
        pts.windows(2)
            .any(|seg| super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol))
            .then_some(SpatialEqualEntity::Arc(arc.id))
    })
}
