// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for evaluation, SubD conversion, flanges, and seams (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_bodies_finite, assert_feature_healthy};
use crate::{
    steps::advanced_surfacing::shared::{
        add_feature, assert_live_ui_text, create_cv_curve, create_nurbs_primitive, exec_cmd,
        list_model_features, submit_line, submit_line_raw,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FreeformConvertToNurbsArgs;
use serde_json::json;

#[given("a disposable scene contains a subdivision body")]
fn given_scene_with_subdiv_body(world: &mut BddWorld) {
    add_feature(
        world,
        "freeformBox",
        json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" }),
    );
}

#[when("I convert it with Keep Originals on")]
fn when_convert_subdiv_keep_originals(world: &mut BddWorld) {
    let features = list_model_features(world);
    let subd = features.last().expect("SubD feature");
    world
        .client()
        .expect("wire client")
        .freeform()
        .convert_to_nurbs(&FreeformConvertToNurbsArgs {
            id: subd.id,
            replace: false,
            name: "SubDConvert1_NURBS".into(),
        })
        .expect("freeform.convert_to_nurbs");
}

#[then("NURBS surfaces with the body's name and shader are created")]
#[then("the subdivision body remains in the scene")]
fn then_nurbs_from_subdiv_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "SubDConvert1_NURBS");
    let features = list_model_features(world);
    assert!(
        features
            .iter()
            .any(|f| f.kind.eq_ignore_ascii_case("freeform")),
        "expected original freeform subdivision body to remain in model.tree"
    );
    assert_bodies_finite(world, 2);
}

#[given("only a NURBS surface is selected")]
fn given_only_nurbs_selected(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "OnlyNurbs1");
}

#[then(r#"nothing is created and the prompt reads "select a subdivision body""#)]
fn then_non_subdiv_prompt(world: &mut BddWorld) {
    assert_live_ui_text(world, "subdivision");
}

#[given("a disposable curved panel with a curve-on-surface is open")]
fn given_curved_panel_with_cos(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SeamPanel1");
    exec_cmd(world, "Surface.ProjectCos");
}

#[when("I create a seam along the curve with offset 2 mm and depth 1 mm and enable stitches")]
fn when_create_seam_and_stitches(world: &mut BddWorld) {
    submit_line(world, "STITCHSEAM 2 1 stitches");
}

#[then("a recessed seam follows the curve and stitch geometry is placed along it")]
fn then_seam_and_stitches_created(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "a recessed seam follows the curve and stitch geometry is placed along it",
    );
}

#[given("a free 3D curve not on any surface")]
fn given_free_3d_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "FreeSeamCrv",
        &[
            [0.0, 0.0, 5.0],
            [3.0, 1.0, 5.0],
            [6.0, 1.0, 5.0],
            [10.0, 0.0, 5.0],
        ],
    );
}

#[when("I pick it for Stitch and Seam")]
fn when_pick_free_curve_for_seam(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "STITCHSEAM FreeSeamCrv");
}

#[then(r#"it is not accepted and the prompt repeats "Select surface curves.""#)]
fn then_free_curve_rejected_for_seam(world: &mut BddWorld) {
    assert_live_ui_text(world, "surface curves");
}
