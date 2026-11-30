// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Parallel constraint tool, Show Constraints glyph overlay, and helpers.
#[path = "owner_spatial_sketch_parallel_axis.rs"]
mod axis;
pub(in crate::owner) use axis::{append_parallel_plane_overlay, append_spline_handle_overlays};

use super::line::SpatialLineToolState;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialAxis, SpatialSketch, SpatialSketchParallelConstraint, align_segment_parallel_to_line,
    },
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

pub(in crate::owner) const PARALLEL_FIRST_PROMPT: &str = "Select line";
pub(in crate::owner) const PARALLEL_SECOND_PROMPT: &str = "Select line, plane or axis";
pub(in crate::owner) const PARALLEL_PLANE_PROMPT: &str = "Select line, arc or spline";

const PARALLEL_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.24,
    b: 0.24,
    a: 1.0,
};
const PARALLEL_NEUTRAL: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.96,
    a: 1.0,
};

#[derive(Default)]
pub(in crate::owner) struct SpatialParallelToolState {
    pub active: bool,
    pub first_line: Option<(DocumentSketchId, SketchEntityId)>,
    pub axis: Option<SpatialAxis>,
    pub highlighted_plane: Option<oblikovati_gui::GuiOriginPlaneKind>,
}

impl SpatialParallelToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first_line = None;
        self.axis = None;
        self.highlighted_plane = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(match self.axis {
            Some(SpatialAxis::Xy | SpatialAxis::Xz | SpatialAxis::Yz) => PARALLEL_PLANE_PROMPT,
            None if self.first_line.is_some() => PARALLEL_SECOND_PROMPT,
            _ => PARALLEL_FIRST_PROMPT,
        })
    }
}

pub(in crate::owner) fn reset_constraint_tools(st: &mut SpatialLineToolState) {
    st.coincident.reset_for_sketch();
    st.colinear.reset_for_sketch();
    st.equal.reset_for_sketch();
    st.parallel.reset_for_sketch();
    st.perpendicular.reset_for_sketch();
    st.tangent.reset_for_sketch();
    st.smooth.reset_for_sketch();
    st.on_face.reset_for_sketch();
    st.curve_on_face.reset_for_sketch();
    st.include_geometry.reset_for_sketch();
    st.intersection_curve.reset_for_sketch();
    st.project_to_surface.reset_for_sketch();
    st.trim.reset_for_sketch();
    st.extend.reset_for_sketch();
    st.split.reset_for_sketch();
    st.transform.reset_for_sketch();
    st.mirror.reset_for_sketch();
    st.silhouette.reset_for_sketch();
    st.dimension.reset_tool();
    st.fix.reset_tool();
}

pub(in crate::owner) fn cancel_active_constraint_tool(st: &mut SpatialLineToolState) -> bool {
    if st.dimension.editor.is_some() {
        st.dimension.editor = None;
        st.dimension.selection = None;
        return true;
    }
    if st.dimension.active {
        st.dimension.reset_tool();
        return true;
    }
    if st.trim.active {
        st.trim.reset_for_sketch();
        return true;
    }
    if st.extend.active {
        st.extend.reset_for_sketch();
        return true;
    }
    if st.split.active {
        st.split.reset_for_sketch();
        return true;
    }
    if st.transform.active {
        st.transform.reset_for_sketch();
        st.pick_cue = None;
        return true;
    }
    if st.mirror.active || st.project_to_surface.active {
        st.mirror.reset_for_sketch();
        st.project_to_surface.reset_for_sketch();
        st.pick_cue = None;
        return true;
    }
    if st.fix.show_constraints_pick {
        st.fix.show_constraints_pick = false;
        st.fix.show_constraints_status = None;
        st.selected_line = None;
        return true;
    }
    if st.fix.active {
        st.fix.active = false;
        return true;
    }
    if st.parallel.active {
        st.parallel.reset_for_sketch();
        return true;
    }
    if st.perpendicular.active {
        if st.perpendicular.pending_escape_step {
            st.perpendicular.pending_escape_step = false;
            return true;
        }
        st.perpendicular.reset_for_sketch();
        return true;
    }
    if st.tangent.active {
        st.tangent.cancel_escape();
        return true;
    }
    if st.smooth.active {
        st.smooth.reset_for_sketch();
        return true;
    }
    if st.on_face.active {
        st.on_face.reset_for_sketch();
        return true;
    }
    if st.equal.active {
        if st.equal.pending_escape_step {
            st.equal.pending_escape_step = false;
            return true;
        }
        st.equal.reset_for_sketch();
        st.pick_cue = None;
        return true;
    }
    if st.colinear.active {
        st.colinear.reset_for_sketch();
        return true;
    }
    if st.coincident.active {
        st.coincident.reset_for_sketch();
        return true;
    }
    st.curve_on_face.cancel_on_escape()
        || st.include_geometry.cancel_on_escape(&mut st.pick_cue)
        || st.intersection_curve.cancel_on_escape()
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
    pub(in crate::owner) fn start_spatial_parallel(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        reset_constraint_tools(st);
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.parallel.active = true;
        st.parallel.first_line = None;
        st.parallel.axis = None;
        true
    }

    pub(in crate::owner) fn start_spatial_parallel_axis(&mut self, axis: SpatialAxis) -> bool {
        self.start_spatial_parallel();
        self.create_features.spatial_sketch.line.parallel.axis = Some(axis);
        true
    }

    pub(in crate::owner) fn pick_spatial_parallel(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let picked = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            pick_parallel_line(spatial, ray, tol)
        };
        let Some(line_id) = picked else {
            if let Some(axis) = self.create_features.spatial_sketch.line.parallel.axis {
                return self
                    .pick_and_apply_spatial_spline_handle(document, sketch_id, ray, tol, axis);
            }
            return Ok(false);
        };
        if let Some(axis) = self.create_features.spatial_sketch.line.parallel.axis {
            self.apply_spatial_parallel_axis(document, sketch_id, line_id, axis)?;
            return Ok(true);
        }
        let Some((first_sketch, first_id)) =
            self.create_features.spatial_sketch.line.parallel.first_line
        else {
            self.create_features.spatial_sketch.line.parallel.first_line =
                Some((sketch_id, line_id));
            return Ok(true);
        };
        if first_sketch != sketch_id || first_id == line_id {
            return Ok(true);
        }
        self.apply_spatial_parallel_pair(document, sketch_id, first_id, line_id)?;
        self.create_features.spatial_sketch.line.parallel.first_line = None;
        Ok(true)
    }

    fn apply_spatial_parallel_pair(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        first_id: SketchEntityId,
        second_id: SketchEntityId,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Parallel", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let first_fixed = current.is_entity_fixed(first_id);
                let second_fixed = current.is_entity_fixed(second_id);
                let (ref_id, mov_id) = if second_fixed && !first_fixed {
                    (second_id, first_id)
                } else {
                    (first_id, second_id)
                };
                let ref_line = current
                    .line(ref_id)
                    .ok_or_else(|| format!("line {ref_id:?}: not found"))?;
                let (ref_a, ref_b) = current
                    .line_endpoints(ref_line)
                    .ok_or_else(|| format!("line {ref_id:?}: missing endpoints"))?;
                let mov_line = current
                    .line(mov_id)
                    .ok_or_else(|| format!("line {mov_id:?}: not found"))?;
                let (mov_a, mov_b) = current
                    .line_endpoints(mov_line)
                    .ok_or_else(|| format!("line {mov_id:?}: missing endpoints"))?;
                let (new_a, new_b) = align_segment_parallel_to_line(mov_a, mov_b, ref_a, ref_b)?;
                let mut points = current.points().to_vec();
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[0]) {
                    slot.position = new_a;
                }
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[1]) {
                    slot.position = new_b;
                }
                let mut parallel = current.parallel_constraints().to_vec();
                if !parallel.iter().any(|c| {
                    (c.first_line == first_id && c.second_line == second_id)
                        || (c.first_line == second_id && c.second_line == first_id)
                }) {
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    parallel.push(SpatialSketchParallelConstraint {
                        id: cid,
                        first_line: first_id,
                        second_line: second_id,
                        hidden: false,
                    });
                }
                let updated = current.with_points_and_parallel_constraints(points, parallel)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
}

fn pick_parallel_line(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    spatial.lines().iter().find_map(|line| {
        let (a, b) = spatial.line_endpoints(line)?;
        super::owner_sweep::ray_hits_segment(ray, [a, b], tol).then_some(line.id)
    })
}

pub(in crate::owner) fn is_line_highlighted_by_parallel(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    state: &SpatialLineToolState,
) -> bool {
    if state.parallel.first_line == Some((sketch.id(), line_id)) {
        return true;
    }
    if state.fix.show_constraints_pick
        && let Some((sid, sel_id)) = state.selected_line
        && sid == sketch.id()
    {
        return sketch.parallel_constraints().iter().any(|c| {
            !c.hidden
                && ((c.first_line == sel_id && c.second_line == line_id)
                    || (c.second_line == sel_id && c.first_line == line_id))
        });
    }
    false
}

pub(in crate::owner) fn count_entity_constraints(
    sketch: &SpatialSketch,
    entity_id: SketchEntityId,
) -> usize {
    let fix = sketch
        .fix_constraints()
        .iter()
        .filter(|c| !c.hidden && c.entity == entity_id)
        .count();
    let parallel = sketch
        .parallel_constraints()
        .iter()
        .filter(|c| !c.hidden && (c.first_line == entity_id || c.second_line == entity_id))
        .count();
    let perpendicular = sketch
        .perpendicular_constraints()
        .iter()
        .filter(|c| !c.hidden && (c.first_line == entity_id || c.second_line == entity_id))
        .count();
    let tangent = sketch
        .tangent_constraints()
        .iter()
        .filter(|c| !c.hidden && (c.spline == entity_id || c.connected_curve == entity_id))
        .count();
    let colinear = sketch
        .colinear_constraints()
        .iter()
        .filter(|c| !c.hidden && (c.first_line == entity_id || c.second_line == entity_id))
        .count();
    let equal = sketch
        .equal_constraints()
        .iter()
        .filter(|c| !c.hidden && (c.first_entity == entity_id || c.second_entity == entity_id))
        .count();
    let axis = sketch
        .axis_constraints()
        .iter()
        .filter(|c| !c.hidden && c.line == entity_id)
        .count();
    let coincident = sketch
        .constraints()
        .iter()
        .filter(|c| !c.hidden && (c.point == entity_id || c.curve == entity_id))
        .count();
    let on_face = sketch
        .on_face_constraints()
        .iter()
        .filter(|c| !c.hidden && c.point == entity_id)
        .count();
    fix + parallel + perpendicular + tangent + colinear + equal + axis + coincident + on_face
}

pub(in crate::owner) fn visible_parallel_glyphs(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    sketch
        .parallel_constraints()
        .iter()
        .filter(|c| is_parallel_glyph_shown(sketch_id, c, st))
        .map(|c| (sketch_id, c.id))
        .collect()
}

pub(in crate::owner) fn append_parallel_glyphs(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
    active_spatial: Option<DocumentSketchId>,
) {
    if active_spatial != Some(sketch.id()) {
        return;
    }
    for rel in sketch.parallel_constraints() {
        if !is_parallel_glyph_shown(sketch.id(), rel, state) {
            continue;
        }
        let Some(pos) = parallel_glyph_position(sketch, rel) else {
            continue;
        };
        let is_active_pick = state.fix.show_constraints_pick
            && (state.selected_line == Some((sketch.id(), rel.first_line))
                || state.selected_line == Some((sketch.id(), rel.second_line)));
        let color = if is_active_pick {
            PARALLEL_RED
        } else {
            PARALLEL_NEUTRAL
        };
        push_double_slash_glyph(axes, pos, color);
    }
}

fn is_parallel_glyph_shown(
    sketch_id: DocumentSketchId,
    rel: &SpatialSketchParallelConstraint,
    state: &SpatialLineToolState,
) -> bool {
    !rel.hidden
        && super::line::visibility::pair_glyph_shown(
            sketch_id,
            rel.first_line,
            rel.second_line,
            state.constraint_visibility.applied.parallel,
            state,
        )
}

fn parallel_glyph_position(
    sketch: &SpatialSketch,
    rel: &SpatialSketchParallelConstraint,
) -> Option<[f64; 3]> {
    let (a, b) = sketch.line_endpoints(sketch.line(rel.first_line)?)?;
    Some([
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5 + 0.30,
        (a[2] + b[2]) * 0.5,
    ])
}

fn push_double_slash_glyph(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], color: Rgba) {
    let ([x, y, z], dx, dy, gap) = (center, 0.08, 0.14, 0.09);
    for (a, b) in [
        ([x - gap - dx, y - dy, z], [x - gap + dx, y + dy, z]),
        ([x + gap - dx, y - dy, z], [x + gap + dx, y + dy, z]),
    ] {
        let item = ViewportDatumAxis {
            endpoints: [a, b],
            color: color.clone(),
            width: 2.2,
            selected: false,
        };
        if item.validate().is_ok() {
            axes.push(item);
        }
    }
}
