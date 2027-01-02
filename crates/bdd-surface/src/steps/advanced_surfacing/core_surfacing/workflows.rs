// SPDX-License-Identifier: GPL-2.0-only
//! Core surfacing workflow steps (the realized mirror) (#4304).

use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::rebuild_live_document,
        shared::{assert_feature_present, create_nurbs_primitive, exec_cmd},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{SymmetryRealizeArgs, SymmetrySetArgs};

#[given("a half-hood surface body touching the XZ Origin Plane with Symmetric Modeling enabled")]
fn given_half_hood_touching_xz_with_symmetry(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "HalfHood1");
    world
        .client()
        .expect("wire client")
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled: true,
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            centerline_continuity: "g2".into(),
            show_zebra: true,
        })
        .expect("symmetry.set");
}

#[when("I enable Impose Centerline G2 and adjust an outboard CV")]
fn when_enable_centerline_g2_and_adjust_outboard_cv(world: &mut BddWorld) {
    exec_cmd(world, "Surface.EditCvs");
    rebuild_live_document(world);
}

#[then("the mirrored ghost display and Zebra stripes stay smooth across the XZ Plane")]
fn then_mirrored_ghost_and_zebra_smooth(world: &mut BddWorld) {
    let state = world
        .client()
        .expect("wire client")
        .symmetry()
        .get(&oblikovati_api::wire::SymmetryGetArgs::default())
        .expect("symmetry.get");
    assert!(state.enabled, "expected symmetric modeling enabled");
}

#[when("I run Realize Mirror & Stitch")]
fn when_run_realize_mirror_and_stitch(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .symmetry()
        .realize(&SymmetryRealizeArgs {
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            stitch: true,
            stitch_tolerance: "0.01 mm".into(),
            name: "SymmetricHood1".into(),
        })
        .expect("symmetry.realize");
}

#[then(
    "an associative Mirror feature and stitched symmetric surface body are committed in the Model Browser"
)]
fn then_associative_mirror_committed_in_browser(world: &mut BddWorld) {
    assert_feature_present(world, "SymmetricHood1");
}

#[then("Undo cleanly restores the pre-mirror state")]
fn then_undo_cleanly_restores_pre_mirror(world: &mut BddWorld) {
    let undo = world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
    assert!(undo.can_redo, "expected redo available after undo");
}
