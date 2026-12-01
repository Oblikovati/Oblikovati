// SPDX-License-Identifier: GPL-2.0-only
//! Helical Curve request evaluation, commit, construction toggle, and delete operations.
use super::super::super::*;
use oblikovati_gui::{GuiHelicalCurveDefinition, GuiHelicalCurveRequest};
use oblikovati_model::{
    history::DocumentSnapshot,
    quantity::Dimension,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketchHelix, SpatialSketchPoint},
};

pub(in crate::owner) fn build_helix_from_request(
    snapshot: &DocumentSnapshot,
    request: &GuiHelicalCurveRequest,
) -> Result<SpatialSketchHelix, String> {
    let diameter = snapshot
        .parameters
        .evaluate_scalar_expression(&request.diameter, Dimension::Length)
        .map_err(|cause| format!("diameter {:?}: {cause}", request.diameter))?
        .value;
    let taper_radians = if request.definition == GuiHelicalCurveDefinition::Spiral {
        0.0
    } else {
        let taper_text = normalize_angle(&request.taper);
        snapshot
            .parameters
            .evaluate_scalar_expression(&taper_text, Dimension::Angle)
            .map_err(|cause| format!("taper {:?}: {cause}", request.taper))?
            .value
    };
    let (pitch, revolutions) = match request.definition {
        GuiHelicalCurveDefinition::PitchAndRevolution | GuiHelicalCurveDefinition::Spiral => {
            let pitch = snapshot
                .parameters
                .evaluate_scalar_expression(&request.pitch, Dimension::Length)
                .map_err(|cause| format!("pitch {:?}: {cause}", request.pitch))?
                .value;
            let revolutions = snapshot
                .parameters
                .evaluate_scalar_expression(&request.revolutions, Dimension::Unitless)
                .map_err(|cause| format!("revolutions {:?}: {cause}", request.revolutions))?
                .value;
            (pitch, revolutions)
        }
        GuiHelicalCurveDefinition::PitchAndHeight => {
            let pitch = snapshot
                .parameters
                .evaluate_scalar_expression(&request.pitch, Dimension::Length)
                .map_err(|cause| format!("pitch {:?}: {cause}", request.pitch))?
                .value;
            let height = snapshot
                .parameters
                .evaluate_scalar_expression(&request.height, Dimension::Length)
                .map_err(|cause| format!("height {:?}: {cause}", request.height))?
                .value;
            let revolutions = if pitch.abs() > 1e-9 {
                height / pitch
            } else {
                0.0
            };
            (pitch, revolutions)
        }
        GuiHelicalCurveDefinition::RevolutionAndHeight => {
            let height = snapshot
                .parameters
                .evaluate_scalar_expression(&request.height, Dimension::Length)
                .map_err(|cause| format!("height {:?}: {cause}", request.height))?
                .value;
            let revolutions = snapshot
                .parameters
                .evaluate_scalar_expression(&request.revolutions, Dimension::Unitless)
                .map_err(|cause| format!("revolutions {:?}: {cause}", request.revolutions))?
                .value;
            let pitch = if revolutions.abs() > 1e-9 {
                height / revolutions
            } else {
                0.0
            };
            (pitch, revolutions)
        }
    };
    let helix = SpatialSketchHelix {
        id: request.edit_helix.unwrap_or(SketchEntityId(1)),
        axis_start: request.axis_start,
        axis_end: request.axis_end,
        start_point: request.start_point,
        diameter,
        pitch,
        revolutions,
        taper_radians,
        construction: false,
        endpoints: None,
    };
    helix.validate()?;
    Ok(helix)
}

fn normalize_angle(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(stem) = trimmed.strip_suffix("degrees") {
        return format!("{stem}deg");
    }
    if let Some(stem) = trimmed.strip_suffix("degree") {
        return format!("{stem}deg");
    }
    if let Some(stem) = trimmed.strip_suffix('°') {
        return format!("{} deg", stem.trim_end());
    }
    trimmed.to_owned()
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
    pub(in crate::owner) fn commit_helical_curve_inner(
        &mut self,
        request: GuiHelicalCurveRequest,
        keep_open: bool,
    ) -> Result<bool, String> {
        self.require_browser_document(request.document)?;
        let validated = self
            .create_features
            .spatial_sketch
            .preview
            .as_ref()
            .filter(|(req, _)| *req == request)
            .and_then(|(_, res)| res.as_ref().ok().copied())
            .ok_or("helical curve: expected a validated preview")?;
        let label = if request.edit_helix.is_some() {
            "Edit Helical Curve"
        } else {
            "Helical Curve"
        };
        let sketch_id = request.sketch;
        let edit_id = request.edit_helix;
        let (p_start, _) = validated.endpoint(false)?;
        let (p_end, _) = validated.endpoint(true)?;
        self.files
            .commands(request.document)
            .map_err(|cause| cause.to_string())?
            .run(label, |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut helices = current.helices().to_vec();
                if let Some(target_id) = edit_id {
                    let slot = helices
                        .iter_mut()
                        .find(|h| h.id == target_id)
                        .ok_or_else(|| format!("helix {target_id:?}: not found"))?;
                    let prev_endpoints = slot.endpoints;
                    if let Some([e0, e1]) = prev_endpoints {
                        if let Some(pt) = points.iter_mut().find(|p| p.id == e0) {
                            pt.position = p_start;
                        }
                        if let Some(pt) = points.iter_mut().find(|p| p.id == e1) {
                            pt.position = p_end;
                        }
                    }
                    *slot = SpatialSketchHelix {
                        id: target_id,
                        construction: slot.construction,
                        endpoints: prev_endpoints,
                        ..validated
                    };
                } else {
                    let e0 = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    let e1 = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(SpatialSketchPoint {
                        id: e0,
                        position: p_start,
                    });
                    points.push(SpatialSketchPoint {
                        id: e1,
                        position: p_end,
                    });
                    let entity_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    helices.push(SpatialSketchHelix {
                        id: entity_id,
                        endpoints: Some([e0, e1]),
                        ..validated
                    });
                }
                let updated = current.with_helices_and_points(points, helices)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features.spatial_sketch.preview = None;
        self.create_features.spatial_sketch.line.helix.pick_stage = 0;
        if !keep_open {
            self.create_features.spatial_sketch.helix_dialog_open = false;
            self.create_features
                .spatial_sketch
                .line
                .helix
                .table_cell_editing = false;
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn toggle_selected_helix_construction(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some((sketch_id, helix_id)) = self
            .create_features
            .spatial_sketch
            .line
            .helix
            .selected_helix
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Toggle Helical Curve Construction", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut helices = current.helices().to_vec();
                if let Some(slot) = helices.iter_mut().find(|h| h.id == helix_id) {
                    slot.construction = !slot.construction;
                }
                let updated = current.with_helices(helices)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn delete_selected_helix(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let target = self
            .create_features
            .spatial_sketch
            .line
            .helix
            .selected_helix
            .or(self
                .create_features
                .spatial_sketch
                .line
                .helix
                .selected_helix_axis);
        let Some((sketch_id, helix_id)) = target else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Delete Helical Curve", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let removed_endpoints = current.helix(helix_id).and_then(|h| h.endpoints);
                let helices: Vec<_> = current
                    .helices()
                    .iter()
                    .copied()
                    .filter(|h| h.id != helix_id)
                    .collect();
                let mut points = current.points().to_vec();
                if let Some([e0, e1]) = removed_endpoints {
                    points.retain(|p| p.id != e0 && p.id != e1);
                }
                let updated = current.with_helices_and_points(points, helices)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features
            .spatial_sketch
            .line
            .helix
            .clear_selection();
        self.create_features.spatial_sketch.context_helix = None;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}

pub(in crate::owner) fn append_helix_candidates_near(
    active: &oblikovati_model::spatial_sketch::SpatialSketch,
    active_id: oblikovati_model::document_sketch::DocumentSketchId,
    target: [f64; 3],
    tol: f64,
    entries: &mut Vec<super::super::pick::SpatialCandidateEntry>,
) {
    let name = active.name().unwrap_or("3D Sketch");
    for h in active.helices() {
        if super::point_distance_to_helix(target, h) <= tol {
            entries.push(super::super::pick::SpatialCandidateEntry {
                label: format!("Curve ({name})"),
                kind: oblikovati_gui::GuiSpatialCandidateKind::Curve,
                position: target,
                sketch_id: active_id,
                point_id: None,
                line_id: None,
                arc_id: None,
                equation_curve_id: None,
                spline_id: None,
                spline_polygon_segment: None,
                helix_id: Some(h.id),
                helix_axis_id: None,
                constraint_id: None,
                dimension_id: None,
            });
        }
        if super::point_distance_to_helix_axis(target, h) <= tol {
            entries.push(super::super::pick::SpatialCandidateEntry {
                label: format!("Curve ({name})"),
                kind: oblikovati_gui::GuiSpatialCandidateKind::Curve,
                position: target,
                sketch_id: active_id,
                point_id: None,
                line_id: None,
                arc_id: None,
                equation_curve_id: None,
                spline_id: None,
                spline_polygon_segment: None,
                helix_id: None,
                helix_axis_id: Some(h.id),
                constraint_id: None,
                dimension_id: None,
            });
        }
    }
}

pub(in crate::owner) fn append_ray_helix_candidates(
    active: &oblikovati_model::spatial_sketch::SpatialSketch,
    active_id: oblikovati_model::document_sketch::DocumentSketchId,
    ray: [[f64; 3]; 2],
    tol: f64,
    entries: &mut Vec<super::super::pick::SpatialCandidateEntry>,
) {
    let name = active.name().unwrap_or("3D Sketch");
    for h in active.helices() {
        if !entries.iter().any(|e| e.helix_id == Some(h.id))
            && let Some(pos) = super::ray_hits_helix_body(ray, h, tol)
        {
            let entry = super::super::pick::SpatialCandidateEntry {
                label: format!("Curve ({name})"),
                kind: oblikovati_gui::GuiSpatialCandidateKind::Curve,
                position: pos,
                sketch_id: active_id,
                point_id: None,
                line_id: None,
                arc_id: None,
                equation_curve_id: None,
                spline_id: None,
                spline_polygon_segment: None,
                helix_id: Some(h.id),
                helix_axis_id: None,
                constraint_id: None,
                dimension_id: None,
            };
            if let Some(axis_idx) = entries.iter().position(|e| e.helix_axis_id == Some(h.id)) {
                entries.insert(axis_idx, entry);
            } else {
                entries.push(entry);
            }
        }
        if !entries.iter().any(|e| e.helix_axis_id == Some(h.id))
            && let Some(pos) = super::ray_hits_helix_axis(ray, h, tol)
        {
            entries.push(super::super::pick::SpatialCandidateEntry {
                label: format!("Curve ({name})"),
                kind: oblikovati_gui::GuiSpatialCandidateKind::Curve,
                position: pos,
                sketch_id: active_id,
                point_id: None,
                line_id: None,
                arc_id: None,
                equation_curve_id: None,
                spline_id: None,
                spline_polygon_segment: None,
                helix_id: None,
                helix_axis_id: Some(h.id),
                constraint_id: None,
                dimension_id: None,
            });
        }
    }
}
