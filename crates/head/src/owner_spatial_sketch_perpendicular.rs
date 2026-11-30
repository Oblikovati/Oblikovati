// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Perpendicular constraint tool, Show Constraints glyph overlay, and helpers.
use super::line::SpatialLineToolState;
use super::parallel::reset_constraint_tools;
use super::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchPerpendicularConstraint, align_segment_perpendicular_to_line,
    },
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

pub(in crate::owner) const PERPENDICULAR_FIRST_PROMPT: &str = "Select line";
pub(in crate::owner) const PERPENDICULAR_SECOND_PROMPT: &str = "Select line, plane or axis";

const PERPENDICULAR_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.24,
    b: 0.24,
    a: 1.0,
};
const PERPENDICULAR_NEUTRAL: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.96,
    a: 1.0,
};

#[derive(Default)]
pub(in crate::owner) struct SpatialPerpendicularToolState {
    pub active: bool,
    pub first_line: Option<(DocumentSketchId, SketchEntityId)>,
    pub from_gallery: bool,
    pub pending_escape_step: bool,
}

impl SpatialPerpendicularToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.first_line = None;
        self.from_gallery = false;
        self.pending_escape_step = false;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(if self.first_line.is_some() {
            PERPENDICULAR_SECOND_PROMPT
        } else {
            PERPENDICULAR_FIRST_PROMPT
        })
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
    pub(in crate::owner) fn dispatch_spatial_constraint_action(
        &mut self,
        action: GuiSpatialSketchAction,
    ) -> Option<Result<bool, String>> {
        let handled = match action {
            GuiSpatialSketchAction::StartCoincident => self.start_spatial_coincident(),
            GuiSpatialSketchAction::StartColinear => self.start_spatial_colinear(),
            GuiSpatialSketchAction::StartDimension => self.start_spatial_dimension(),
            GuiSpatialSketchAction::ToggleDrivenDimension => self.toggle_spatial_driven_dimension(),
            GuiSpatialSketchAction::SetDimensionEditorText(text) => {
                self.set_spatial_dimension_editor_text(text)
            }
            GuiSpatialSketchAction::ConfirmDimensionEditor => {
                return Some(self.confirm_spatial_dimension_editor());
            }
            GuiSpatialSketchAction::CloseDimensionEditor => {
                return Some(self.close_spatial_dimension_editor());
            }
            GuiSpatialSketchAction::OpenDimensionEditor(id) => {
                return Some(self.open_spatial_dimension_editor(id));
            }
            GuiSpatialSketchAction::StartEqual => self.start_spatial_equal(false),
            GuiSpatialSketchAction::StartEqualFromSearch => self.start_spatial_equal(true),
            GuiSpatialSketchAction::StartFix => self.start_spatial_fix(),
            GuiSpatialSketchAction::StartParallel => self.start_spatial_parallel(),
            GuiSpatialSketchAction::StartParallelAxis(axis) => {
                self.start_spatial_parallel_axis(axis)
            }
            GuiSpatialSketchAction::StartPerpendicular => self.start_spatial_perpendicular(true),
            GuiSpatialSketchAction::StartPerpendicularFromSearch => {
                self.start_spatial_perpendicular(false)
            }
            GuiSpatialSketchAction::StartTangent => self.start_spatial_tangent(),
            GuiSpatialSketchAction::StartSmooth => self.start_spatial_smooth(),
            GuiSpatialSketchAction::StartOnFace => self.start_spatial_on_face(),
            GuiSpatialSketchAction::StartShowConstraints => self.start_spatial_show_constraints(),
            GuiSpatialSketchAction::StartTrim => self.start_spatial_trim(),
            GuiSpatialSketchAction::StartExtend => self.start_spatial_extend(),
            GuiSpatialSketchAction::StartSplit => self.start_spatial_split(),
            GuiSpatialSketchAction::StartTransform | GuiSpatialSketchAction::RepeatTransform => {
                self.start_spatial_transform()
            }
            GuiSpatialSketchAction::SetTransformMode(mode) => self.set_spatial_transform_mode(mode),
            GuiSpatialSketchAction::SetTransformSpace(space) => {
                self.set_spatial_transform_space(space)
            }
            GuiSpatialSketchAction::StartTransformLocate => self.start_spatial_transform_locate(),
            GuiSpatialSketchAction::StartTransformOrient => self.start_spatial_transform_orient(),
            GuiSpatialSketchAction::PickTransformOriginAxis(axis) => {
                self.pick_spatial_transform_origin_axis(axis)
            }
            GuiSpatialSketchAction::CancelTransform => self.cancel_spatial_transform(),
            GuiSpatialSketchAction::StartMirror | GuiSpatialSketchAction::RepeatMirror => {
                self.start_spatial_mirror()
            }
            GuiSpatialSketchAction::SetMirrorPickMode(mode) => {
                self.set_spatial_mirror_pick_mode(mode)
            }
            GuiSpatialSketchAction::PickMirrorOriginPlane(plane) => {
                self.pick_spatial_mirror_origin_plane(plane)
            }
            GuiSpatialSketchAction::ApplyMirror => return Some(self.apply_spatial_mirror()),
            GuiSpatialSketchAction::CloseMirror => self.close_spatial_mirror(),
            GuiSpatialSketchAction::StartInsertAcad => {
                let st = &mut self.create_features.spatial_sketch.line;
                st.active = false;
                st.arc.mode = None;
                st.arc.points.clear();
                st.bend.active = false;
                reset_constraint_tools(st);
                st.clear_pending_input();
                true
            }
            GuiSpatialSketchAction::CancelInsertAcad => false,
            _ => return self.handle_spatial_visibility_action(&action).map(Ok),
        };
        Some(Ok(handled))
    }

    pub(in crate::owner) fn start_spatial_perpendicular(&mut self, from_gallery: bool) -> bool {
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
        st.perpendicular.active = true;
        st.perpendicular.first_line = None;
        st.perpendicular.from_gallery = from_gallery;
        st.perpendicular.pending_escape_step = false;
        true
    }

    pub(in crate::owner) fn pick_spatial_perpendicular(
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
            pick_perpendicular_line(spatial, ray, tol)
        };
        let Some(line_id) = picked else {
            return Ok(false);
        };
        let Some((first_sketch, first_id)) = self
            .create_features
            .spatial_sketch
            .line
            .perpendicular
            .first_line
        else {
            let perp = &mut self.create_features.spatial_sketch.line.perpendicular;
            perp.first_line = Some((sketch_id, line_id));
            perp.pending_escape_step = perp.from_gallery;
            return Ok(true);
        };
        if first_sketch != sketch_id || first_id == line_id {
            return Ok(true);
        }
        self.apply_spatial_perpendicular_pair(document, sketch_id, first_id, line_id)?;
        let perp = &mut self.create_features.spatial_sketch.line.perpendicular;
        perp.first_line = None;
        perp.pending_escape_step = false;
        Ok(true)
    }

    fn apply_spatial_perpendicular_pair(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        first_id: SketchEntityId,
        second_id: SketchEntityId,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Perpendicular", |snapshot, ids| {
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
                let (new_a, new_b) =
                    align_segment_perpendicular_to_line(mov_a, mov_b, ref_a, ref_b)?;
                let mut points = current.points().to_vec();
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[0]) {
                    slot.position = new_a;
                }
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[1]) {
                    slot.position = new_b;
                }
                let mut perpendicular = current.perpendicular_constraints().to_vec();
                if !perpendicular.iter().any(|c| {
                    (c.first_line == first_id && c.second_line == second_id)
                        || (c.first_line == second_id && c.second_line == first_id)
                }) {
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    perpendicular.push(SpatialSketchPerpendicularConstraint {
                        id: cid,
                        first_line: first_id,
                        second_line: second_id,
                        hidden: false,
                    });
                }
                let updated =
                    current.with_points_and_perpendicular_constraints(points, perpendicular)?;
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

fn pick_perpendicular_line(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    spatial.lines().iter().find_map(|line| {
        let (a, b) = spatial.line_endpoints(line)?;
        super::owner_sweep::ray_hits_segment(ray, [a, b], tol).then_some(line.id)
    })
}

pub(in crate::owner) fn is_line_highlighted_green_by_perpendicular(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    state: &SpatialLineToolState,
) -> bool {
    if state.perpendicular.first_line == Some((sketch.id(), line_id))
        && state.perpendicular.pending_escape_step
    {
        return true;
    }
    if state.fix.show_constraints_pick
        && let Some((sid, sel_id)) = state.selected_line
        && sid == sketch.id()
    {
        return sketch.perpendicular_constraints().iter().any(|c| {
            !c.hidden
                && (c.first_line == sel_id || c.second_line == sel_id)
                && (c.first_line == line_id || c.second_line == line_id)
        });
    }
    false
}

pub(in crate::owner) fn is_line_highlighted_blue_by_perpendicular(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    state: &SpatialLineToolState,
) -> bool {
    state.perpendicular.first_line == Some((sketch.id(), line_id))
        && !state.perpendicular.pending_escape_step
}

pub(in crate::owner) fn visible_perpendicular_glyphs(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    sketch
        .perpendicular_constraints()
        .iter()
        .filter(|c| is_perpendicular_glyph_shown(sketch_id, c, st))
        .map(|c| (sketch_id, c.id))
        .collect()
}

pub(in crate::owner) fn append_perpendicular_glyphs(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
    active_spatial: Option<DocumentSketchId>,
) {
    if active_spatial != Some(sketch.id()) {
        return;
    }
    for rel in sketch.perpendicular_constraints() {
        if !is_perpendicular_glyph_shown(sketch.id(), rel, state) {
            continue;
        }
        let Some(pos) = perpendicular_glyph_position(sketch, rel) else {
            continue;
        };
        let is_active_pick = state.fix.show_constraints_pick
            && (state.selected_line == Some((sketch.id(), rel.first_line))
                || state.selected_line == Some((sketch.id(), rel.second_line)));
        let color = if is_active_pick {
            PERPENDICULAR_RED
        } else {
            PERPENDICULAR_NEUTRAL
        };
        push_perpendicular_glyph(axes, pos, color);
    }
}

fn is_perpendicular_glyph_shown(
    sketch_id: DocumentSketchId,
    rel: &SpatialSketchPerpendicularConstraint,
    state: &SpatialLineToolState,
) -> bool {
    !rel.hidden
        && super::line::visibility::pair_glyph_shown(
            sketch_id,
            rel.first_line,
            rel.second_line,
            state.constraint_visibility.applied.perpendicular,
            state,
        )
}

fn perpendicular_glyph_position(
    sketch: &SpatialSketch,
    rel: &SpatialSketchPerpendicularConstraint,
) -> Option<[f64; 3]> {
    let line = sketch.line(rel.first_line)?;
    let (a, b) = sketch.line_endpoints(line)?;
    Some([
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5 + 0.30,
        (a[2] + b[2]) * 0.5,
    ])
}

fn push_perpendicular_glyph(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], color: Rgba) {
    let [x, y, z] = center;
    let half_w = 0.14;
    let base_y = y - 0.10;
    let top_y = y + 0.16;
    let segments = [
        ([x - half_w, base_y, z], [x + half_w, base_y, z]),
        ([x, base_y, z], [x, top_y, z]),
    ];
    for (a, b) in segments {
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
