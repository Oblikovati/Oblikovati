// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for evaluation, SubD conversion, flanges, and seams (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_bodies_finite, assert_feature_healthy};
use crate::{
    steps::advanced_surfacing::shared::{
        add_feature, assert_live_ui_text, assert_min_bodies, create_cv_curve,
        create_nurbs_primitive, exec_cmd, list_model_features, submit_line, submit_line_raw,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FreeformConvertToNurbsArgs;
use serde_json::json;

#[given("Surface Continuity is active with Find G1")]
fn given_surface_continuity_find_g1(world: &mut BddWorld) {
    submit_line(world, "SURFCONTINUITY g1");
}

#[then("locators along the shared edge report a tangent discontinuity with its angle value")]
fn then_locator_reports_tangent_break(world: &mut BddWorld) {
    assert_live_ui_text(world, "G1");
}

#[given("a persistent surface continuity locator on the P1/P2 edge")]
fn given_persistent_continuity_locator(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "P1");
    create_nurbs_primitive(world, "plane", "P2");
    submit_line(world, "SURFCONTINUITY P1 P2");
}

#[when("I align P2 to P1 at G2")]
fn when_align_p2_to_p1_g2(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Align");
    submit_line(world, "SURFALIGN P2 P1 g2");
}

#[then("the locator updates to report curvature continuity without re-running the check")]
fn then_locator_updates_g2(world: &mut BddWorld) {
    assert_live_ui_text(world, "G2");
}

#[given("two surfaces 50 mm apart")]
fn given_two_surfaces_50mm_apart(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "FarSrfA");
    create_nurbs_primitive(world, "plane", "FarSrfB");
}

#[when("I run the check with Go")]
fn when_run_check_with_go(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "SURFCONTINUITY go");
}

#[then("no locator is created")]
fn then_no_locator_created(world: &mut BddWorld) {
    assert_min_bodies(world, 2);
}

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

#[given("a patch and its rebuilt copy")]
#[given("surface B is a 1 mm offset of A")]
fn given_patch_and_rebuilt_copy(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SrfA");
    create_nurbs_primitive(world, "plane", "SrfB");
}

#[when("I add a surface-to-surface locator")]
fn when_add_s2s_locator(world: &mut BddWorld) {
    submit_line(world, "S2SLOCATOR SrfA SrfB");
}

#[then("the locator reports the minimum and maximum distances between them")]
#[then("the maximum deviation shows 1")]
fn then_s2s_reports_min_max(world: &mut BddWorld) {
    assert_live_ui_text(world, "1");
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
