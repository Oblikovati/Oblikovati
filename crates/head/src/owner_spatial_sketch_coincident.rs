// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Coincident constraint tool, Fix constraint, and free-point overlays.
use super::line::SpatialLineToolState;
use super::pick::ray_distance_to_point;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchCoincident, SpatialSketchFixConstraint,
        project_point_onto_supporting_line,
    },
    theme::Rgba,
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

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn start_spatial_coincident(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.coincident.active = true;
        st.coincident.first = None;
        st.colinear.reset_for_sketch();
        st.equal.reset_for_sketch();
        true
    }

    pub(in crate::owner) fn pick_spatial_coincident(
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
            pick_coincident_target(spatial, ray, tol)
        };
        let Some(target) = picked else {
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
        match (first, second) {
            (Point(p1), Point(p2)) if p1 != p2 => {
                self.files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?
                    .run("3D Coincident", |snapshot, ids| {
                        let current = snapshot
                            .sketches
                            .spatial(sketch_id)
                            .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                            .clone();
                        let target_pos = current
                            .point(p2)
                            .ok_or_else(|| format!("point {p2:?}: not found"))?
                            .position;
                        let mut points = current.points().to_vec();
                        if let Some(slot) = points.iter_mut().find(|p| p.id == p1) {
                            slot.position = target_pos;
                        }
                        let mut constraints = current.constraints().to_vec();
                        if !constraints.iter().any(|c| {
                            (c.point == p1 && c.curve == p2) || (c.point == p2 && c.curve == p1)
                        }) {
                            let cid = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            constraints.push(SpatialSketchCoincident {
                                id: cid,
                                point: p1,
                                curve: p2,
                                hidden: false,
                            });
                        }
                        let lines = current.lines().to_vec();
                        let annotations = current.length_annotations().to_vec();
                        let updated = current.with_lines_and_constraints(
                            points,
                            lines,
                            constraints,
                            annotations,
                        )?;
                        snapshot
                            .sketches
                            .replace_spatial(updated)
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                self.part_scenes.invalidate_presentation();
                Ok(())
            }
            (Point(pt_id), Line(line_id)) | (Line(line_id), Point(pt_id)) => {
                self.files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?
                    .run("3D Coincident", |snapshot, ids| {
                        let current = snapshot
                            .sketches
                            .spatial(sketch_id)
                            .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                            .clone();
                        let pt_pos = current
                            .point(pt_id)
                            .ok_or_else(|| format!("point {pt_id:?}: not found"))?
                            .position;
                        let line = current
                            .line(line_id)
                            .ok_or_else(|| format!("line {line_id:?}: not found"))?;
                        let (a, b) = current
                            .line_endpoints(line)
                            .ok_or_else(|| format!("line {line_id:?}: missing endpoints"))?;
                        let projected = project_point_onto_supporting_line(pt_pos, a, b)?;
                        let mut points = current.points().to_vec();
                        if let Some(slot) = points.iter_mut().find(|p| p.id == pt_id) {
                            slot.position = projected;
                        }
                        let mut constraints = current.constraints().to_vec();
                        if !constraints
                            .iter()
                            .any(|c| c.point == pt_id && c.curve == line_id)
                        {
                            let cid = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            constraints.push(SpatialSketchCoincident {
                                id: cid,
                                point: pt_id,
                                curve: line_id,
                                hidden: false,
                            });
                        }
                        let lines = current.lines().to_vec();
                        let annotations = current.length_annotations().to_vec();
                        let updated = current.with_lines_and_constraints(
                            points,
                            lines,
                            constraints,
                            annotations,
                        )?;
                        snapshot
                            .sketches
                            .replace_spatial(updated)
                            .map_err(|cause| cause.to_string())
                    })
                    .map_err(|cause| cause.to_string())?;
                self.part_scenes.invalidate_presentation();
                Ok(())
            }
            _ => Ok(()),
        }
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
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Fix", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut fixes = current.fix_constraints().to_vec();
                if !fixes.iter().any(|f| f.entity == entity_id) {
                    let fid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    fixes.push(SpatialSketchFixConstraint {
                        id: fid,
                        entity: entity_id,
                        hidden: false,
                    });
                }
                let updated = current.with_fix_constraints(fixes)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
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

const POINT_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const POINT_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const POINT_HOVER_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const FIX_GLYPH_GOLD: Rgba = Rgba {
    r: 0.95,
    g: 0.82,
    b: 0.20,
    a: 1.0,
};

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
        let color = if selected {
            POINT_SELECTED_BLUE
        } else if hovered {
            POINT_HOVER_GREEN
        } else {
            POINT_PURPLE
        };
        push_cross(axes, pt.position, 0.16, color, selected);
    }
    if state.show_constraints && active_spatial == Some(sketch.id()) {
        for fix in sketch.fix_constraints() {
            if fix.hidden {
                continue;
            }
            if let Some(pos) = fix_glyph_position(sketch, fix) {
                push_cross(axes, pos, 0.24, FIX_GLYPH_GOLD, false);
            }
        }
    }
}

pub(in crate::owner) fn fix_glyph_position(
    sketch: &SpatialSketch,
    fix: &SpatialSketchFixConstraint,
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

fn push_cross(
    axes: &mut Vec<ViewportDatumAxis>,
    center: [f64; 3],
    half: f64,
    color: Rgba,
    selected: bool,
) {
    for dir in [[half, 0.0, 0.0], [0.0, half, 0.0], [0.0, 0.0, half]] {
        let item = ViewportDatumAxis {
            endpoints: [
                [center[0] - dir[0], center[1] - dir[1], center[2] - dir[2]],
                [center[0] + dir[0], center[1] + dir[1], center[2] + dir[2]],
            ],
            color: color.clone(),
            width: 2.2,
            selected,
        };
        if item.validate().is_ok() {
            axes.push(item);
        }
    }
}
