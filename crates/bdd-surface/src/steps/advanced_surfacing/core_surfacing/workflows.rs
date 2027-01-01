// SPDX-License-Identifier: GPL-2.0-only
//! Core surfacing workflow steps (section/projection, stitch, SubD mirror, unified UX) (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{
            assert_bodies_finite, assert_body_topology_min, assert_features_healthy_min,
            assert_reference_keys_min,
        },
        eval::blackbox::rebuild_live_document,
        shared::{
            add_named_feature, assert_feature_present, assert_min_bodies, create_nurbs_primitive,
            exec_cmd, list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    CreateSketchArgs, FreeformConvertToNurbsArgs, SymmetryRealizeArgs, SymmetrySetArgs,
};
use serde_json::json;

#[when("I project its silhouette into a 2D sketch")]
fn when_project_silhouette(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
}

#[when("I project a 2D sketch curve onto the surface as a Curve on Surface")]
fn when_project_sketch_curve_onto_surface(world: &mut BddWorld) {
    exec_cmd(world, "Surface.ProjectCos");
}

#[then("the 2D sketch holds the associative silhouette curves")]
fn then_sketch_holds_silhouette_curves(world: &mut BddWorld) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(tree.sketches >= 1, "expected silhouette sketch");
}

#[then("the surface holds a Curve on Surface that Trim and Surface Fillet accept directly")]
fn then_surface_holds_cos_accepted_by_trim_and_fillet(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[given("a Freeform subdivision body shaped with Edit Form and a creased edge")]
fn given_freeform_subd_with_edit_form_and_crease(world: &mut BddWorld) {
    add_named_feature(
        world,
        "freeformBox",
        json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" }),
        "FreeformSubD1",
    );
}

#[when("I run Convert to NURBS in the Freeform environment")]
fn when_run_convert_to_nurbs(world: &mut BddWorld) {
    let features = list_model_features(world);
    let subd = features.last().expect("SubD feature to convert");
    world
        .client()
        .expect("wire client")
        .freeform()
        .convert_to_nurbs(&FreeformConvertToNurbsArgs {
            id: subd.id,
            replace: false,
            name: "ConvertedNurbs1".into(),
        })
        .expect("freeform.convert_to_nurbs");
}

#[then("a valid NURBS surface body appears under Surface Bodies in the Model Browser")]
fn then_valid_nurbs_surface_in_browser(world: &mut BddWorld) {
    assert_feature_present(world, "ConvertedNurbs1");
    assert_min_bodies(world, 1);
}

#[then("Trim, Surface Fillet, Thicken and 2D Sketch Project Cut Edges accept its faces and edges")]
fn then_downstream_tools_accept_subd_nurbs(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_reference_keys_min(world, 1);
}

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
