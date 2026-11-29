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
        self.create_features.spatial_sketch.pick_seq += 1;
        let sequence = self.create_features.spatial_sketch.pick_seq;
        self.create_features.spatial_sketch.last_pick = Some(GuiHelicalCurveViewportPick {
            sequence,
            document,
            point,
        });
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
}
