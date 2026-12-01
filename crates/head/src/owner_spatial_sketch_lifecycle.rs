// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch environment entry, re-entry, finish, and undo-resume lifecycle.
use super::*;
use oblikovati_model::{document_sketch::DocumentSketchId, spatial_sketch::SpatialSketch};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn start_spatial_sketch(&mut self, document: u64) -> Result<bool, String> {
        self.require_browser_document(document)?;
        if self.active_spatial_sketch_for(document).is_some() {
            return self.finish_spatial_sketch(document);
        }
        let selected_spatial = self
            .selected_browser_sketches(document)
            .into_iter()
            .find(|&id| {
                self.files
                    .workspace()
                    .session(document)
                    .ok()
                    .and_then(|s| s.snapshot().sketches.spatial(id))
                    .is_some()
            });
        if let Some(existing) = selected_spatial {
            return self.edit_spatial_sketch(document, existing);
        }
        let sketch_id = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Start 3D Sketch", |snapshot, ids| {
                let id = ids.allocate_sketch().map_err(|cause| cause.to_string())?;
                let ordinal = snapshot.sketches.spatial_sketches().len() + 1;
                let sketch = SpatialSketch::new(
                    id,
                    Some(format!("3D Sketch{ordinal}")),
                    Vec::new(),
                    Vec::new(),
                )?;
                snapshot
                    .sketches
                    .add_spatial(sketch)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features.spatial_sketch.active = Some((document, sketch_id));
        self.create_features.spatial_sketch.last_finished = None;
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.context_helix = None;
        self.create_features.spatial_sketch.line.reset_for_sketch();
        Ok(true)
    }

    pub(in crate::owner) fn edit_spatial_sketch(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<bool, String> {
        self.require_browser_document(document)?;
        let exists = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .sketches
            .spatial(sketch)
            .is_some();
        if !exists {
            return Err(format!(
                "3D sketch {sketch:?}: expected an existing spatial sketch"
            ));
        }
        self.create_features.spatial_sketch.active = Some((document, sketch));
        self.create_features.spatial_sketch.last_finished = None;
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.context_helix = None;
        self.create_features.spatial_sketch.line.reset_for_sketch();
        Ok(true)
    }

    pub(in crate::owner) fn finish_spatial_sketch(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        self.create_features.spatial_sketch.active = None;
        self.create_features.spatial_sketch.last_finished = Some((document, sketch_id));
        self.create_features.spatial_sketch.helix_dialog_open = false;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.context_helix = None;
        self.create_features.spatial_sketch.line.reset_for_sketch();
        self.part_scenes.ensure_current(&mut self.files, document)?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn try_undo_finish_spatial_sketch(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        if self.active_spatial_sketch_for(document).is_some() {
            return Ok(false);
        }
        let Some((finished_doc, sketch_id)) = self.create_features.spatial_sketch.last_finished
        else {
            return Ok(false);
        };
        if finished_doc != document {
            return Ok(false);
        }
        self.create_features.spatial_sketch.last_finished = None;
        self.edit_spatial_sketch(document, sketch_id)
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

    pub(in crate::owner) fn unhide_all_spatial_constraints(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
    ) -> Result<(), String> {
        let has_hidden = self
            .files
            .workspace()
            .session(document)
            .ok()
            .and_then(|s| s.snapshot().sketches.spatial(sketch_id))
            .is_some_and(|sp| {
                sp.axis_constraints().iter().any(|c| c.hidden)
                    || sp.constraints().iter().any(|c| c.hidden)
            });
        if !has_hidden {
            return Ok(());
        }
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Show All Constraints", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut constraints = current.constraints().to_vec();
                for c in &mut constraints {
                    c.hidden = false;
                }
                let mut axis_constraints = current.axis_constraints().to_vec();
                for c in &mut axis_constraints {
                    c.hidden = false;
                }
                let points = current.points().to_vec();
                let lines = current.lines().to_vec();
                let annotations = current.length_annotations().to_vec();
                let updated = current
                    .with_lines_and_constraints(points, lines, constraints, annotations)?
                    .with_axis_constraints(axis_constraints)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())
    }

    pub(in crate::owner) fn pick_spatial_line_viewport(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(None);
        };
        let tol = tolerance.unwrap_or(0.35).max(0.25);
        if let Some(handled) = self.pick_spatial_constraint_tool(document, sketch_id, ray, tol)? {
            return Ok(Some(handled));
        }
        if !self.create_features.spatial_sketch.line.tool_active() {
            return self.pick_spatial_ready_mode(document, sketch_id, ray, tol);
        }
        if let Some(handled) =
            self.pick_spatial_draw_or_surface_tool(document, sketch_id, ray, tol)?
        {
            return Ok(Some(handled));
        }
        if let Some(handled) =
            self.pick_spatial_silhouette_or_curve_on_face(document, sketch_id, ray)?
        {
            return Ok(Some(handled));
        }
        if self
            .create_features
            .spatial_sketch
            .line
            .equation_curve
            .active
        {
            return Ok(Some(false));
        }
        self.pick_spatial_line_or_arc_point(document, sketch_id, ray, tol)
    }
}

pub(in crate::owner) fn append_dimension_and_cross_3d_candidates(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    active_id: DocumentSketchId,
    target: [f64; 3],
    tol: f64,
    entries: &mut Vec<super::pick::SpatialCandidateEntry>,
) {
    use oblikovati_gui::GuiSpatialCandidateKind;
    if let Some(active) = snapshot.sketches.spatial(active_id) {
        for dim in active.dimensions() {
            if super::planar_pick::dimension_reaches_point(active, dim, target, tol) {
                entries.push(super::pick::SpatialCandidateEntry {
                    label: "Constraint".into(),
                    kind: GuiSpatialCandidateKind::Constraint,
                    position: target,
                    sketch_id: active_id,
                    point_id: None,
                    line_id: None,
                    arc_id: None,
                    equation_curve_id: None,
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: Some(dim.id),
                });
            }
        }
    }
    for sketch in snapshot.sketches.spatial_sketches() {
        if sketch.id() == active_id || !sketch.visible() {
            continue;
        }
        let name = sketch.name().unwrap_or("3D Sketch");
        for pt in sketch.points() {
            if super::pick::distance3(pt.position, target) <= tol {
                entries.push(super::pick::SpatialCandidateEntry {
                    label: format!("Point ({name})"),
                    kind: GuiSpatialCandidateKind::Point,
                    position: pt.position,
                    sketch_id: sketch.id(),
                    point_id: Some(pt.id),
                    line_id: None,
                    arc_id: None,
                    equation_curve_id: None,
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: None,
                });
            }
        }
        for line in sketch.lines() {
            if let Some((a, b)) = sketch.line_endpoints(line)
                && super::pick::point_distance_to_segment(target, a, b) <= tol
            {
                entries.push(super::pick::SpatialCandidateEntry {
                    label: format!("Curve ({name})"),
                    kind: GuiSpatialCandidateKind::Curve,
                    position: target,
                    sketch_id: sketch.id(),
                    point_id: None,
                    line_id: Some(line.id),
                    arc_id: None,
                    equation_curve_id: None,
                    spline_id: None,
                    spline_polygon_segment: None,
                    helix_id: None,
                    helix_axis_id: None,
                    constraint_id: None,
                    dimension_id: None,
                });
            }
        }
    }
}

pub(in crate::owner) fn pick_other_spatial_sketch_entity(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    active_id: DocumentSketchId,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<(
    DocumentSketchId,
    oblikovati_model::sketch::SketchEntityId,
    bool,
    [f64; 3],
    String,
)> {
    let pt_tol = tol.min(0.28);
    for sketch in snapshot.sketches.spatial_sketches() {
        if sketch.id() == active_id || !sketch.visible() {
            continue;
        }
        let name = sketch.name().unwrap_or("3D Sketch");
        for pt in sketch.points() {
            if super::pick::ray_distance_to_point(ray, pt.position) <= pt_tol {
                return Some((
                    sketch.id(),
                    pt.id,
                    true,
                    pt.position,
                    format!("1. Point ({name})"),
                ));
            }
        }
        for line in sketch.lines() {
            if let Some((a, b)) = sketch.line_endpoints(line)
                && super::owner_sweep::ray_hits_segment(ray, [a, b], tol)
            {
                let mid = [
                    (a[0] + b[0]) * 0.5,
                    (a[1] + b[1]) * 0.5,
                    (a[2] + b[2]) * 0.5,
                ];
                return Some((
                    sketch.id(),
                    line.id,
                    false,
                    mid,
                    format!("1. Curve ({name})"),
                ));
            }
        }
    }
    None
}
