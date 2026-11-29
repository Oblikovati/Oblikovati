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
}
