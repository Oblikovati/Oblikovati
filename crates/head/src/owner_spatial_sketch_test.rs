// SPDX-License-Identifier: GPL-2.0-only
//! Test helpers for 3D spatial sketch and helical spring BDD scenarios (#3918).
use super::*;
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::GuiHelicalCurveViewportPick;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(crate) fn pick_helical_curve_point_for_test(&mut self, document: u64, point: [f64; 3]) {
        let sp = &mut self.create_features.spatial_sketch;
        sp.pick_seq += 1;
        let sequence = sp.pick_seq;
        sp.last_pick = Some(GuiHelicalCurveViewportPick {
            sequence,
            document,
            point,
        });
        sp.line.helix.pick_stage = (sp.line.helix.pick_stage + 1).min(3);
    }

    pub(crate) fn first_spatial_helix_points_for_test(
        &self,
        document: u64,
    ) -> ([f64; 3], [f64; 3]) {
        let session = self.files.workspace().session(document).unwrap();
        let helix = session
            .snapshot()
            .sketches
            .spatial_sketches()
            .iter()
            .flat_map(|s| s.helices())
            .next()
            .expect("expected a spatial helix");
        let mid = helix.point_at(helix.revolutions * 0.5).unwrap();
        let (start, _) = helix.endpoint(false).unwrap();
        (mid, start)
    }

    pub(crate) fn add_centered_circle_to_active_sketch_for_test(
        &mut self,
        document: u64,
        radius: f64,
    ) {
        let sketch_id = self
            .active_sketch_edit()
            .expect("expected an active 2D sketch")
            .sketch;
        let datums = self
            .part_scenes
            .datum_evaluation(&mut self.files, document)
            .unwrap();
        self.files
            .commands(document)
            .unwrap()
            .run("Circle", |snapshot, ids| {
                let mut geometry = snapshot.sketches.get(sketch_id).unwrap().geometry().clone();
                let center = ids.allocate_sketch_entity().unwrap();
                let circle = ids.allocate_sketch_entity().unwrap();
                geometry.add_point(center, [0.0, 0.0]).unwrap();
                geometry.add_circle(circle, center, radius).unwrap();
                snapshot
                    .sketches
                    .replace_geometry(sketch_id, geometry)
                    .unwrap();
                let solved = snapshot
                    .solve_one_document_sketch_with_datums(
                        sketch_id,
                        oblikovati_solve::nonlinear::SolveOptions::default(),
                        &mut || false,
                        &datums,
                    )
                    .unwrap();
                snapshot.sketches = solved.candidate;
                Ok::<_, String>(())
            })
            .unwrap();
    }

    pub(crate) fn active_spatial_sketch_snapshot_for_test(
        &self,
        document: u64,
    ) -> Option<oblikovati_model::spatial_sketch::SpatialSketch> {
        let sketch_id = self.active_spatial_sketch_for(document)?;
        let session = self.files.workspace().session(document).ok()?;
        session.snapshot().sketches.spatial(sketch_id).cloned()
    }

    pub(crate) fn find_spatial_sketch_by_name_for_test(
        &self,
        document: u64,
        name: &str,
    ) -> Option<oblikovati_model::document_sketch::DocumentSketchId> {
        let session = self.files.workspace().session(document).ok()?;
        session
            .snapshot()
            .sketches
            .spatial_sketches()
            .iter()
            .find(|s| s.name() == Some(name))
            .map(|s| s.id())
    }

    pub(crate) fn first_planar_line_endpoint_for_test(
        &self,
        document: u64,
        sketch_name: &str,
    ) -> Option<[f64; 3]> {
        let session = self.files.workspace().session(document).ok()?;
        let eval = self.part_scenes.current(session).ok();
        let planes =
            eval.map(|e| e as &dyn oblikovati_model::feature::work_plane::WorkPlaneResolver);
        let sketch = session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name)?;
        let pt = sketch.geometry().points().first()?;
        sketch.plane(planes).ok()?.to_model(pt.position).ok()
    }

    pub(crate) fn datum_overlay_for_test(&mut self) -> crate::HeadDatumPlaneUpdate {
        self.datum_planes_for_view().unwrap()
    }

    pub(crate) fn dispatch_spatial_action_for_test(
        &mut self,
        action: oblikovati_gui::GuiSpatialSketchAction,
    ) {
        self.spatial_sketch_command(action).unwrap();
    }

    pub(crate) fn rename_active_spatial_sketch_for_test(&mut self, document: u64, name: &str) {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .expect("expected active spatial sketch");
        let new_name = name.to_owned();
        self.files
            .commands(document)
            .unwrap()
            .run("Rename 3D Sketch", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or("active spatial sketch missing")?
                    .clone();
                snapshot
                    .sketches
                    .replace_spatial(current.with_name(Some(new_name.clone())))
                    .map_err(|cause| cause.to_string())
            })
            .unwrap();
    }

    pub(crate) fn bend_annotation_points_for_test(
        &self,
        document: u64,
    ) -> Vec<(SketchEntityId, [f64; 3], [f64; 3], String)> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Vec::new();
        };
        let Ok(session) = self.files.workspace().session(document) else {
            return Vec::new();
        };
        let Some(sketch) = session.snapshot().sketches.spatial(sketch_id) else {
            return Vec::new();
        };
        sketch
            .radius_annotations()
            .iter()
            .filter_map(|ann| {
                let (mid, text) = super::bend::bend_leader_segment(sketch, ann)?;
                let leader_mid = [
                    mid[0] + (text[0] - mid[0]) * 0.6,
                    mid[1] + (text[1] - mid[1]) * 0.6,
                    mid[2] + (text[2] - mid[2]) * 0.6,
                ];
                Some((ann.id, leader_mid, text, ann.display_label()))
            })
            .collect()
    }

    pub(crate) fn axis_constraint_glyph_points_for_test(
        &self,
        document: u64,
    ) -> Vec<(SketchEntityId, SketchEntityId, [f64; 3])> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Vec::new();
        };
        let Ok(session) = self.files.workspace().session(document) else {
            return Vec::new();
        };
        let Some(sketch) = session.snapshot().sketches.spatial(sketch_id) else {
            return Vec::new();
        };
        sketch
            .axis_constraints()
            .iter()
            .filter(|c| !c.hidden)
            .filter_map(|c| {
                let pos = super::bend::axis_glyph_position(sketch, c)?;
                Some((c.id, c.line, pos))
            })
            .collect()
    }

    pub(crate) fn add_spatial_control_vertex_spline_for_test(
        &mut self,
        document: u64,
        positions: &[[f64; 3]],
        construction: bool,
    ) -> SketchEntityId {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .expect("expected active 3D sketch");
        let spline_id = self
            .files
            .commands(document)
            .unwrap()
            .run("Control Vertex Spline", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut splines = current.splines().to_vec();
                let mut control_vertices = Vec::with_capacity(positions.len());
                for &pos in positions {
                    let pt_id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    points.push(oblikovati_model::spatial_sketch::SpatialSketchPoint {
                        id: pt_id,
                        position: pos,
                    });
                    control_vertices.push(pt_id);
                }
                let spline_id = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                splines.push(
                    oblikovati_model::spatial_sketch::SpatialSketchControlVertexSpline {
                        id: spline_id,
                        control_vertices,
                        construction,
                        polygon_visible: true,
                        kind: Default::default(),
                    },
                );
                let updated = current.with_splines_and_points(points, splines)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(spline_id)
            })
            .unwrap();
        self.part_scenes.invalidate_presentation();
        spline_id
    }

    pub(crate) fn add_spatial_axis_constraint_for_test(
        &mut self,
        document: u64,
        line_id: SketchEntityId,
        axis: oblikovati_model::spatial_sketch::SpatialAxis,
    ) -> SketchEntityId {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .expect("expected active 3D sketch");
        let constraint_id = self
            .files
            .commands(document)
            .unwrap()
            .run("Parallel to Axis", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut axes = current.axis_constraints().to_vec();
                let cid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                axes.push(
                    oblikovati_model::spatial_sketch::SpatialSketchAxisConstraint {
                        id: cid,
                        line: line_id,
                        axis,
                        hidden: false,
                    },
                );
                let updated = current.with_axis_constraints(axes)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(cid)
            })
            .unwrap();
        self.part_scenes.invalidate_presentation();
        constraint_id
    }

    pub(crate) fn add_spatial_free_point_for_test(
        &mut self,
        document: u64,
        position: [f64; 3],
        center_point: bool,
    ) -> SketchEntityId {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .expect("expected active 3D sketch");
        let point_id = self
            .files
            .commands(document)
            .unwrap()
            .run("3D Point", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut centers = current.center_points().to_vec();
                let pid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                points.push(oblikovati_model::spatial_sketch::SpatialSketchPoint {
                    id: pid,
                    position,
                });
                if center_point {
                    centers.push(pid);
                }
                let arcs = current.arcs().to_vec();
                let updated = current.with_arcs_and_points(points, arcs, centers)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(pid)
            })
            .unwrap();
        self.part_scenes.invalidate_presentation();
        point_id
    }

    pub(crate) fn add_spatial_line_for_test(
        &mut self,
        document: u64,
        start: [f64; 3],
        end: [f64; 3],
    ) -> SketchEntityId {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .expect("expected active 3D sketch");
        let line_id = self
            .files
            .commands(document)
            .unwrap()
            .run("3D Line", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut lines = current.lines().to_vec();
                let a = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let b = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let lid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                points.push(oblikovati_model::spatial_sketch::SpatialSketchPoint {
                    id: a,
                    position: start,
                });
                points.push(oblikovati_model::spatial_sketch::SpatialSketchPoint {
                    id: b,
                    position: end,
                });
                lines.push(oblikovati_model::spatial_sketch::SpatialSketchLine {
                    id: lid,
                    endpoints: [a, b],
                    construction: false,
                });
                let constraints = current.constraints().to_vec();
                let annotations = current.length_annotations().to_vec();
                let updated =
                    current.with_lines_and_constraints(points, lines, constraints, annotations)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(lid)
            })
            .unwrap();
        self.part_scenes.invalidate_presentation();
        line_id
    }

    pub(crate) fn add_spatial_connected_line_for_test(
        &mut self,
        document: u64,
        start_point: SketchEntityId,
        end: [f64; 3],
    ) -> SketchEntityId {
        let sketch_id = self
            .active_spatial_sketch_for(document)
            .expect("expected active 3D sketch");
        let line_id = self
            .files
            .commands(document)
            .unwrap()
            .run("3D Line", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut points = current.points().to_vec();
                let mut lines = current.lines().to_vec();
                let b = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                let lid = ids
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                points.push(oblikovati_model::spatial_sketch::SpatialSketchPoint {
                    id: b,
                    position: end,
                });
                lines.push(oblikovati_model::spatial_sketch::SpatialSketchLine {
                    id: lid,
                    endpoints: [start_point, b],
                    construction: false,
                });
                let constraints = current.constraints().to_vec();
                let annotations = current.length_annotations().to_vec();
                let updated =
                    current.with_lines_and_constraints(points, lines, constraints, annotations)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(lid)
            })
            .unwrap();
        self.part_scenes.invalidate_presentation();
        line_id
    }

    pub(crate) fn fix_constraint_glyph_points_for_test(
        &self,
        document: u64,
    ) -> Vec<(SketchEntityId, SketchEntityId, [f64; 3])> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Vec::new();
        };
        let Ok(session) = self.files.workspace().session(document) else {
            return Vec::new();
        };
        let Some(sketch) = session.snapshot().sketches.spatial(sketch_id) else {
            return Vec::new();
        };
        sketch
            .fix_constraints()
            .iter()
            .filter(|c| !c.hidden)
            .filter_map(|c| {
                let pos = super::coincident::fix_glyph_position(sketch, c)?;
                Some((c.id, c.entity, pos))
            })
            .collect()
    }
}
