// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Perpendicular constraint tool, Show Constraints glyph overlay, and helpers.
use super::line::SpatialLineToolState;
use super::parallel::reset_constraint_tools;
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

impl_desktop_owner! {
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
                self.start_spatial_parallel_axis(
                    crate::runtime::gui_dto_bridge::spatial_axis_from_gui(axis),
                )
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
        let st = self.reset_spatial_tool_state();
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
        let Some(line_id) = self.query_spatial_sketch(document, sketch_id, |s| {
            super::shared::pick_spatial_line_by_ray(s, ray, tol)
        })?
        else {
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
        self.update_spatial_sketch(document, sketch_id, "3D Perpendicular", |current, ids| {
            let (ref_id, mov_id) =
                super::shared::order_by_fix_priority(&current, first_id, second_id);
            let pair = super::shared::resolve_line_pair_endpoints(&current, ref_id, mov_id)?;
            let (new_a, new_b) = align_segment_perpendicular_to_line(
                pair.mov_a, pair.mov_b, pair.ref_a, pair.ref_b,
            )?;
            let points =
                super::shared::updated_points_for_segment(&current, pair.mov_endpoints, new_a, new_b);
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
            current.with_points_and_perpendicular_constraints(points, perpendicular)
        })?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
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
    super::shared::visible_constraint_glyphs(
        sketch_id,
        spatial_snap,
        SpatialSketch::perpendicular_constraints,
        |c| is_perpendicular_glyph_shown(sketch_id, c, st),
        |c| c.id,
    )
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
        let Some([x, y, z]) = super::shared::line_midpoint_y_offset(sketch, rel.first_line, 0.30)
        else {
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
        let (half_w, base_y, top_y) = (0.14, y - 0.10, y + 0.16);
        super::shared::push_datum_glyph_segments(
            axes,
            &[
                ([x - half_w, base_y, z], [x + half_w, base_y, z]),
                ([x, base_y, z], [x, top_y, z]),
            ],
            color,
            2.2,
        );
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
