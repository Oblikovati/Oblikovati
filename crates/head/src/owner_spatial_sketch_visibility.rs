// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch Constraint Visibility dialog actions, filter predicates, and glyph overlays.
use super::super::*;
use super::SpatialLineToolState;
use oblikovati_gui::{
    GuiConstraintVisibilityFilters, GuiSpatialConstraintFilter, GuiSpatialSketchAction,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId, sketch::SketchEntityId, spatial_sketch::SpatialSketch,
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const CONSTRAINT_GOLD: Rgba = Rgba {
    r: 0.96,
    g: 0.80,
    b: 0.24,
    a: 1.0,
};
const LINE_SELECTED_BLUE: Rgba = Rgba {
    r: 0.24,
    g: 0.62,
    b: 0.98,
    a: 1.0,
};
const HOVER_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const ON_FACE_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.18,
    b: 0.18,
    a: 1.0,
};

pub(in crate::owner) fn entity_glyph_shown(
    sketch_id: DocumentSketchId,
    entity: SketchEntityId,
    filter_enabled: bool,
    state: &SpatialLineToolState,
) -> bool {
    filter_enabled
        && (state.show_constraints || state.fix.shown_entities.contains(&(sketch_id.0, entity.0)))
}

pub(in crate::owner) fn pair_glyph_shown(
    sketch_id: DocumentSketchId,
    a: SketchEntityId,
    b: SketchEntityId,
    filter_enabled: bool,
    state: &SpatialLineToolState,
) -> bool {
    filter_enabled
        && (state.show_constraints
            || state.fix.shown_entities.contains(&(sketch_id.0, a.0))
            || state.fix.shown_entities.contains(&(sketch_id.0, b.0)))
}

pub(in crate::owner) fn visible_coincident_glyphs(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    let filter = st.constraint_visibility.applied.coincident;
    sketch
        .constraints()
        .iter()
        .filter(|c| !c.hidden && pair_glyph_shown(sketch_id, c.point, c.curve, filter, st))
        .map(|c| (sketch_id, c.id))
        .collect()
}

pub(in crate::owner) fn visible_axis_glyphs(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    let filter = st.constraint_visibility.applied.parallel;
    let mut out: Vec<_> = sketch
        .axis_constraints()
        .iter()
        .filter(|a| !a.hidden && entity_glyph_shown(sketch_id, a.line, filter, st))
        .map(|a| (sketch_id, a.id))
        .collect();
    if st.show_constraints && filter {
        for h in &st.spline.active_handles {
            if h.sketch_id == sketch_id && h.axis_constraint.is_some() && !h.hidden_constraint {
                out.push((sketch_id, h.endpoint_id));
            }
        }
    }
    out
}

pub(in crate::owner) fn visible_on_face_glyphs(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    sketch
        .on_face_constraints()
        .iter()
        .filter(|f| !f.hidden && entity_glyph_shown(sketch_id, f.point, true, st))
        .map(|f| (sketch_id, f.id))
        .collect()
}

pub(in crate::owner) fn append_coincident_axis_and_on_face_glyphs(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
    active_spatial: Option<DocumentSketchId>,
) {
    if active_spatial != Some(sketch.id()) {
        return;
    }
    let applied = state.constraint_visibility.applied;
    for constraint in sketch.constraints() {
        if constraint.hidden
            || !pair_glyph_shown(
                sketch.id(),
                constraint.point,
                constraint.curve,
                applied.coincident,
                state,
            )
        {
            continue;
        }
        if let Some(pt) = sketch.point(constraint.point) {
            let sel = state.selected_constraint == Some((sketch.id(), constraint.id));
            let color = if sel {
                LINE_SELECTED_BLUE
            } else {
                CONSTRAINT_GOLD
            };
            push_cross(axes, pt.position, 0.28, color, sel);
        }
    }
    for axis in sketch.axis_constraints() {
        if axis.hidden || !entity_glyph_shown(sketch.id(), axis.line, applied.parallel, state) {
            continue;
        }
        let sel = state.bend.selected_axis_constraint == Some((sketch.id(), axis.id));
        let hov = !sel && state.spline.hovered_axis_constraint == Some((sketch.id(), axis.id));
        let active_pick = state.fix.show_constraints_pick
            && state.selected_line == Some((sketch.id(), axis.line));
        let glyph_color = if sel {
            LINE_SELECTED_BLUE
        } else if hov {
            HOVER_GREEN
        } else if active_pick {
            ON_FACE_RED
        } else {
            CONSTRAINT_GOLD
        };
        if let Some(pos) = super::super::bend::axis_glyph_position(sketch, axis) {
            push_cross(axes, pos, 0.24, glyph_color, sel || active_pick);
        }
        if (sel || hov)
            && let Some(line) = sketch.line(axis.line)
            && let Some((a, b)) = sketch.line_endpoints(line)
        {
            let dir = axis.axis.unit();
            let mid = [
                (a[0] + b[0]) * 0.5,
                (a[1] + b[1]) * 0.5,
                (a[2] + b[2]) * 0.5,
            ];
            let ext = 4.0;
            let p0 = [
                mid[0] - dir[0] * ext,
                mid[1] - dir[1] * ext,
                mid[2] - dir[2] * ext,
            ];
            let p1 = [
                mid[0] + dir[0] * ext,
                mid[1] + dir[1] * ext,
                mid[2] + dir[2] * ext,
            ];
            let ref_color = if sel { LINE_SELECTED_BLUE } else { HOVER_GREEN };
            push_seg(axes, p0, p1, ref_color, 2.0, sel);
        }
    }
    if state.show_constraints && applied.parallel {
        for h in &state.spline.active_handles {
            if h.sketch_id != sketch.id() || h.axis_constraint.is_none() || h.hidden_constraint {
                continue;
            }
            if let Some(ep) = sketch.point(h.endpoint_id).map(|p| p.position) {
                let pos = [
                    ep[0] + h.dir[0] * (h.len * 0.5) + 0.55,
                    ep[1] + h.dir[1] * (h.len * 0.5),
                    ep[2] + h.dir[2] * (h.len * 0.5),
                ];
                let key = (sketch.id(), h.endpoint_id);
                let sel = state.spline.selected_handle_constraint == Some(key);
                let hov = !sel && state.spline.hovered_handle_constraint == Some(key);
                let color = if sel {
                    LINE_SELECTED_BLUE
                } else if hov {
                    HOVER_GREEN
                } else {
                    CONSTRAINT_GOLD
                };
                push_cross(axes, pos, 0.24, color, sel);
            }
        }
    }
    for rel in sketch.on_face_constraints() {
        if rel.hidden || !entity_glyph_shown(sketch.id(), rel.point, true, state) {
            continue;
        }
        if let Some(pt) = sketch.point(rel.point) {
            let active_pick = state.fix.show_constraints_pick
                && state.arc.selected_point == Some((sketch.id(), rel.point));
            let color = if active_pick {
                ON_FACE_RED
            } else {
                CONSTRAINT_GOLD
            };
            push_cross(axes, pt.position, 0.26, color, active_pick);
        }
    }
}

fn push_seg(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
) {
    let item = ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width,
        selected,
    };
    if item.validate().is_ok() {
        axes.push(item);
    }
}

fn push_cross(
    axes: &mut Vec<ViewportDatumAxis>,
    center: [f64; 3],
    half: f64,
    color: Rgba,
    selected: bool,
) {
    let [x, y, z] = center;
    let width = if selected { 2.6 } else { 2.0 };
    push_seg(
        axes,
        [x - half, y, z],
        [x + half, y, z],
        color.clone(),
        width,
        selected,
    );
    push_seg(
        axes,
        [x, y - half, z],
        [x, y + half, z],
        color.clone(),
        width,
        selected,
    );
    push_seg(
        axes,
        [x, y, z - half],
        [x, y, z + half],
        color,
        width,
        selected,
    );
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
    pub(in crate::owner) fn handle_spatial_visibility_action(
        &mut self,
        action: &GuiSpatialSketchAction,
    ) -> Option<bool> {
        let cv = &mut self
            .create_features
            .spatial_sketch
            .line
            .constraint_visibility;
        match *action {
            GuiSpatialSketchAction::OpenConstraintVisibilityDialog => {
                cv.draft = cv.applied;
                cv.open = true;
                Some(true)
            }
            GuiSpatialSketchAction::ToggleConstraintVisibilityFilter(filter) => {
                cv.draft.toggle(filter);
                Some(true)
            }
            GuiSpatialSketchAction::ConstraintVisibilitySelectAll => {
                cv.draft = GuiConstraintVisibilityFilters::all_selected();
                Some(true)
            }
            GuiSpatialSketchAction::ConstraintVisibilityClearAll => {
                cv.draft = GuiConstraintVisibilityFilters::all_cleared();
                Some(true)
            }
            GuiSpatialSketchAction::ApplyConstraintVisibility => {
                cv.applied = cv.draft;
                Some(true)
            }
            GuiSpatialSketchAction::AcceptConstraintVisibility => {
                cv.applied = cv.draft;
                cv.open = false;
                Some(true)
            }
            GuiSpatialSketchAction::CancelConstraintVisibility => {
                cv.draft = cv.applied;
                cv.open = false;
                Some(true)
            }
            _ => None,
        }
    }

    pub(in crate::owner) fn active_spatial_sketch_has_geometry(&self) -> bool {
        let Some(document) = self.files.workspace().active_document() else {
            return false;
        };
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return false;
        };
        self.files
            .workspace()
            .session(document)
            .ok()
            .and_then(|s| s.snapshot().sketches.spatial(sketch_id))
            .is_some_and(|sp| {
                !sp.lines().is_empty()
                    || !sp.arcs().is_empty()
                    || !sp.splines().is_empty()
                    || !sp.points().is_empty()
            })
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn add_spatial_on_face_constraint_for_test(
        &mut self,
        document: u64,
        point_id: SketchEntityId,
        face_index: usize,
    ) -> Result<SketchEntityId, String> {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .ok_or_else(|| "no active 3D sketch".to_string())?;
        let created = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D On Face", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let mut rels = current.on_face_constraints().to_vec();
                rels.push(
                    oblikovati_model::spatial_sketch::SpatialSketchOnFaceConstraint {
                        id: cid,
                        point: point_id,
                        face_index,
                        hidden: false,
                    },
                );
                let updated = current.with_on_face_constraints(rels)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(cid)
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(created)
    }

    pub(in crate::owner) fn hide_selected_spatial_constraint(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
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
}

#[allow(dead_code)]
fn _assert_filter_variant(_: GuiSpatialConstraintFilter) {}
