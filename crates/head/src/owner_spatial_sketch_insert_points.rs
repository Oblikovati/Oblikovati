// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner actions for 3D Sketch Insert -> Points (`OpenInsertPoints` / `ImportPoints`).
use super::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    spatial_sketch::{
        SpatialPointImportMode, SpatialSketchControlVertexSpline, SpatialSketchLine,
        SpatialSketchPoint,
    },
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn spatial_insert_points_action(
        &mut self,
        document: u64,
        action: GuiSpatialSketchAction,
    ) -> Result<bool, String> {
        match action {
            GuiSpatialSketchAction::OpenInsertPoints => {
                if self.active_spatial_sketch_for(document).is_none() {
                    return Ok(false);
                }
                let center_mode = self
                    .create_features
                    .spatial_sketch
                    .line
                    .point
                    .center_point_mode;
                self.create_features.spatial_sketch.line.reset_for_sketch();
                self.create_features
                    .spatial_sketch
                    .line
                    .point
                    .center_point_mode = center_mode;
                Ok(true)
            }
            GuiSpatialSketchAction::ImportPoints { path, mode } => {
                let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
                    return Ok(false);
                };
                self.commit_imported_spatial_points(document, sketch_id, &path, mode)
            }
            _ => Ok(false),
        }
    }

    fn commit_imported_spatial_points(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        path: &str,
        mode: SpatialPointImportMode,
    ) -> Result<bool, String> {
        let coords = parse_point_file(path)?;
        if coords.is_empty() {
            return Err(format!("import points: no XYZ coordinates found in {path}"));
        }
        let is_center = self
            .create_features
            .spatial_sketch
            .line
            .point
            .center_point_mode;
        let construction = false;
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Import Points", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut lines = current.lines().to_vec();
                let mut center_points = current.center_points().to_vec();
                let mut added_ids = Vec::with_capacity(coords.len());
                for position in coords {
                    let id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(SpatialSketchPoint { id, position });
                    if mode == SpatialPointImportMode::CreatePoints && is_center {
                        center_points.push(id);
                    }
                    added_ids.push(id);
                }
                let updated = match mode {
                    SpatialPointImportMode::CreatePoints => {
                        let arcs = current.arcs().to_vec();
                        current.with_arcs_and_points(points, arcs, center_points)?
                    }
                    SpatialPointImportMode::CreateLines => {
                        for pair in added_ids.windows(2) {
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            lines.push(SpatialSketchLine {
                                id,
                                endpoints: [pair[0], pair[1]],
                                construction,
                            });
                        }
                        let constraints = current.constraints().to_vec();
                        let lengths = current.length_annotations().to_vec();
                        current.with_lines_and_constraints(points, lines, constraints, lengths)?
                    }
                    SpatialPointImportMode::CreateSpline => {
                        let mut splines = current.splines().to_vec();
                        if added_ids.len() >= 3 {
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            splines.push(SpatialSketchControlVertexSpline {
                                id,
                                control_vertices: added_ids,
                                kind: oblikovati_model::spatial_sketch::SpatialSplineKind::ControlVertex,
                                construction,
                                polygon_visible: true,
                            });
                        }
                        current.with_splines_and_points(points, splines)?
                    }
                };
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}

fn parse_point_file(path: &str) -> Result<Vec<[f64; 3]>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|cause| format!("import points: failed to read {path}: {cause}"))?;
    let mut coords = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let values: Vec<f64> = trimmed
            .split(|c: char| c == ',' || c == ';' || c == '\t' || c.is_whitespace())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<f64>().ok())
            .filter(|val| val.is_finite())
            .collect();
        if values.len() >= 3 {
            coords.push([values[0], values[1], values[2]]);
        }
    }
    Ok(coords)
}
