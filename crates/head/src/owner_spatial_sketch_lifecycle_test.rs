// SPDX-License-Identifier: GPL-2.0-only
//! Test helpers for 3D Sketch Shared Tool Lifecycle canonical BDD scenarios.
use super::part_overlap::PartOverlapChooserState;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{DistanceMeasure, PlanarConstraint, SketchEllipse2D, SketchEntityId, SketchPlane},
    spatial_sketch::{
        SpatialSketchCoincident, SpatialSketchDimension, SpatialSketchDimensionKind,
        SpatialSketchLine, SpatialSketchPoint,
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
    pub(crate) fn part_overlap_state_for_test(&self) -> PartOverlapChooserState {
        self.create_features.spatial_sketch.part_overlap.clone()
    }

    pub(crate) fn pick_part_overlap_for_test(
        &mut self,
        document: u64,
        target: [f64; 3],
        ray: [[f64; 3]; 2],
        tol: f64,
        select_other_face_first: bool,
    ) -> Result<Vec<String>, String> {
        self.pick_part_overlap_at_point(document, target, ray, tol, select_other_face_first)
    }

    pub(crate) fn open_part_overlap_dropdown_for_test(&mut self) {
        self.create_features
            .spatial_sketch
            .part_overlap
            .dropdown_open = true;
    }

    pub(crate) fn choose_part_overlap_for_test(
        &mut self,
        document: u64,
        index: usize,
    ) -> Result<bool, String> {
        self.choose_part_overlap_candidate(document, index)
    }

    pub(crate) fn select_browser_sketch_for_test(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) {
        let _ = self.files.commands(document).map(|mut c| {
            let _ = c.set_browser_sketch_selection(
                Some(sketch),
                oblikovati_session::selection::SelectionClickMode::Replace,
                false,
            );
        });
    }

    pub(crate) fn clear_part_overlap_for_test(&mut self) {
        self.create_features.spatial_sketch.part_overlap.clear();
        self.create_features
            .spatial_sketch
            .line
            .clear_all_selections();
        self.model_face = None;
        self.face_appearance_picks.clear();
        self.model_edges.clear();
        self.model_pick_cue = None;
    }

    pub(crate) fn add_spatial_length_dimension_for_test(
        &mut self,
        document: u64,
        line_index: usize,
        offset: [f64; 3],
    ) -> Result<SketchEntityId, String> {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .ok_or("expected active 3D sketch")?;
        let did = self
            .files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("3D Dimension", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or("3D sketch not found")?
                    .clone();
                let line = current
                    .lines()
                    .get(line_index)
                    .ok_or("line index out of range")?;
                let (a, b) = current.line_endpoints(line).ok_or("line endpoints")?;
                let len_mm = super::pick::distance3(a, b) * 10.0;
                let mid = [
                    (a[0] + b[0]) * 0.5 + offset[0],
                    (a[1] + b[1]) * 0.5 + offset[1],
                    (a[2] + b[2]) * 0.5 + offset[2],
                ];
                let id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                let name = current.next_dimension_name();
                let mut dims = current.dimensions().to_vec();
                dims.push(SpatialSketchDimension {
                    id,
                    name,
                    kind: SpatialSketchDimensionKind::Length { line: line.id },
                    value: len_mm,
                    driven: false,
                    text_position: mid,
                });
                let points = current.points().to_vec();
                let arcs = current.arcs().to_vec();
                let updated = current.with_points_arcs_and_dimensions(points, arcs, dims)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(did)
    }

    pub(crate) fn add_spatial_coincident_for_test(
        &mut self,
        document: u64,
        point_id: SketchEntityId,
        curve_id: SketchEntityId,
    ) -> Result<SketchEntityId, String> {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .ok_or("expected active 3D sketch")?;
        let cid = self
            .files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("3D Coincident", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or("3D sketch not found")?
                    .clone();
                let points = current.points().to_vec();
                let lines = current.lines().to_vec();
                let mut constraints = current.constraints().to_vec();
                let annotations = current.length_annotations().to_vec();
                let id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                constraints.push(SpatialSketchCoincident {
                    id,
                    point: point_id,
                    curve: curve_id,
                    hidden: false,
                    external_sketch: None,
                });
                let updated =
                    current.with_lines_and_constraints(points, lines, constraints, annotations)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(cid)
    }

    pub(crate) fn add_spatial_line_direct_for_test(
        &mut self,
        document: u64,
        a: [f64; 3],
        b: [f64; 3],
    ) -> Result<SketchEntityId, String> {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .ok_or("expected active 3D sketch")?;
        let lid = self
            .files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("3D Line", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or("3D sketch not found")?
                    .clone();
                let mut points = current.points().to_vec();
                let mut lines = current.lines().to_vec();
                let p0 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                let p1 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                let l = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                points.push(SpatialSketchPoint {
                    id: p0,
                    position: a,
                });
                points.push(SpatialSketchPoint {
                    id: p1,
                    position: b,
                });
                lines.push(SpatialSketchLine {
                    id: l,
                    endpoints: [p0, p1],
                    construction: false,
                });
                let constraints = current.constraints().to_vec();
                let annotations = current.length_annotations().to_vec();
                let updated =
                    current.with_lines_and_constraints(points, lines, constraints, annotations)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(l)
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(lid)
    }

    pub(crate) fn create_planar_sketch_with_shape_for_test(
        &mut self,
        document: u64,
        kind: &str,
    ) -> Result<DocumentSketchId, String> {
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Create Planar Sketch", |snapshot, ids| {
                let sketch_id = ids.allocate_sketch().map_err(|e| e.to_string())?;
                let mut geom = oblikovati_model::sketch::Sketch2D::default();
                match kind {
                    "rectangle" | "rectangle_dim" | "rectangle_crossing" => {
                        let p0 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        let p1 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        let p2 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        let p3 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        geom.add_point(p0, [-3.0, -2.0])
                            .map_err(|e| e.to_string())?;
                        geom.add_point(p1, [1.0, -2.0]).map_err(|e| e.to_string())?;
                        geom.add_point(p2, [1.0, 2.0]).map_err(|e| e.to_string())?;
                        geom.add_point(p3, [-3.0, 2.0]).map_err(|e| e.to_string())?;
                        let mut left_line = None;
                        for (a, b, idx) in [(p0, p1, 0), (p1, p2, 1), (p2, p3, 2), (p3, p0, 3)] {
                            let lid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                            geom.add_line(lid, [a, b]).map_err(|e| e.to_string())?;
                            if idx == 3 {
                                left_line = Some(lid);
                            }
                        }
                        if kind == "rectangle_dim"
                            && let Some(_lid) = left_line
                        {
                            let cid = ids
                                .allocate_sketch_constraint(sketch_id)
                                .map_err(|e| e.to_string())?;
                            geom.add_constraint(
                                cid,
                                PlanarConstraint::Distance {
                                    points: [p3, p0],
                                    measure: DistanceMeasure::Aligned,
                                    parameter: 1,
                                },
                            )
                            .map_err(|e| e.to_string())?;
                            geom.set_dimension_text_point(cid, [-4.5, 0.0])
                                .map_err(|e| e.to_string())?;
                        }
                        if kind == "rectangle_crossing" {
                            let qa = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                            let qb = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                            let ql = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                            geom.add_point(qa, [-4.5, 0.0]).map_err(|e| e.to_string())?;
                            geom.add_point(qb, [-1.5, 0.0]).map_err(|e| e.to_string())?;
                            geom.add_line(ql, [qa, qb]).map_err(|e| e.to_string())?;
                        }
                    }
                    "circle" => {
                        let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        let ci = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        geom.add_point(c, [-3.0, 0.0]).map_err(|e| e.to_string())?;
                        geom.add_circle(ci, c, 1.8).map_err(|e| e.to_string())?;
                    }
                    "ellipse" => {
                        let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        let el = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                        geom.add_point(c, [-3.0, 0.0]).map_err(|e| e.to_string())?;
                        let ellipse = SketchEllipse2D::new(el, c, [1.0, 0.0], [2.2, 1.2])
                            .map_err(|e| e.to_string())?;
                        geom.add_ellipse(ellipse).map_err(|e| e.to_string())?;
                    }
                    _ => {}
                }
                let name = format!("Sketch{}", snapshot.sketches.sketches().len() + 1);
                snapshot
                    .sketches
                    .add(sketch_id, &name, SketchPlane::xy(), geom)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(sketch_id)
            })
            .map_err(|e| e.to_string())
    }
}
