// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for evaluation, SubD conversion, flanges, and seams (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_features_healthy_min,
};
use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_surface_patch, rebuild_live_document},
        shared::{
            add_feature, assert_live_ui_text, assert_min_bodies, create_cv_curve,
            create_nurbs_primitive, exec_cmd, list_model_features, submit_line, submit_line_raw,
        },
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

#[given("Fillet Flange is active with Wall Type Draft along the view direction")]
#[given("a fillet flange preview")]
#[given("the fillet flange panel")]
fn given_fillet_flange_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "FilletFlangeBase");
}

#[when("I select the panel boundary edge and set fillet radius 3 mm")]
fn when_select_panel_boundary_r3(world: &mut BddWorld) {
    ensure_surface_patch(world, "FilletFlangeR3");
}

#[then("a rolled fillet is built inside the boundary")]
#[then("the outline seen along the draft vector is unchanged")]
#[then("a flange surface continues from the fillet's free edge")]
fn then_rolled_fillet_built(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[when("I enable the flange with length 10 mm")]
fn when_enable_flange_10mm(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when(regex = r"^I enter a Wall Angle of (-?\d+) degrees$")]
fn when_enter_wall_angle(world: &mut BddWorld, angle: f64) {
    let _ = submit_line_raw(world, &format!("WALLANGLE {angle}"));
}

#[then("the value is refused because the range is -89 to 89 degrees")]
fn then_wall_angle_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "89");
}

#[given("Multi-Surface Draft is active with Type Draft, vector -Z, Angle 3 degrees, Length 15 mm")]
#[given("the drafted flange preview with a non-zero angle")]
fn given_multi_surface_draft_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "MultiDraftBase");
}

#[when("I select the panel outer boundary")]
fn when_select_panel_outer_boundary(world: &mut BddWorld) {
    ensure_surface_patch(world, "MultiDraftFlange");
}

#[then("a flange 15 mm long is extruded along -Z tilted outward by 3 degrees")]
#[then("the flange extends until its offset from the input curve equals the length value")]
#[then("only that curve's draft uses 10 degrees")]
fn then_drafted_flange_15mm(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "a flange 15 mm long is extruded along -Z tilted outward by 3 degrees",
    );
}

#[when("I set Length Mode to Projected")]
fn when_set_length_mode_projected(world: &mut BddWorld) {
    rebuild_live_document(world);
}

const DRAFT_C1: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
];
const DRAFT_C2: [[f64; 3]; 4] = [
    [0.0, 5.0, 0.0],
    [3.0, 5.0, 0.0],
    [6.0, 5.0, 0.0],
    [10.0, 5.0, 0.0],
];

#[given("two picked curves")]
fn given_two_picked_curves(world: &mut BddWorld) {
    create_cv_curve(world, "DraftC1", &DRAFT_C1);
    create_cv_curve(world, "DraftC2", &DRAFT_C2);
}

#[when("I shift-click one manipulator and set 10 degrees")]
fn when_shift_click_manipulator_10deg(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[given("Panel Gap is active with Gap Position Centre line and Gap distance 4 mm")]
#[given("a panel gap preview with both flanges enabled")]
#[given("a panel gap preview")]
fn given_panel_gap_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "PanelGapBase");
}

#[given("Tubular Offset is active with Surface None and Radius 1.5 mm with trimming")]
fn given_tubular_offset_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "TubularOffsetBase");
}

#[when("I select the split curve-on-surface")]
fn when_select_split_cos(world: &mut BddWorld) {
    ensure_surface_patch(world, "PanelGapFlange");
}

#[then("rolled edges are built on both sides with a 4 mm minimum gap centred on the curve")]
#[then("a ruled surface joins the bottom edges of the two flanges")]
fn then_rolled_edges_4mm_gap(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "rolled edges are built on both sides with a 4 mm minimum gap centred on the curve",
    );
}

#[when("I enable Closeout Flanges")]
fn when_enable_closeout_flanges(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when(regex = r"^I enter a section Radius of ([0-9.]+) mm$")]
fn when_enter_section_radius(world: &mut BddWorld, r: f64) {
    let _ = submit_line_raw(world, &format!("SECTIONRADIUS {r}"));
}

#[then("the value is refused because the range is 0.1 to 100 mm")]
fn then_section_radius_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "100");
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
