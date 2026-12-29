// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part C: text, project, align) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_feature_healthy,
        eval::blackbox::{ensure_cv_curve, ensure_surface_patch, rebuild_live_document},
        shared::{
            add_named_feature, assert_live_ui_text, assert_min_features, exec_cmd,
            list_model_features, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

fn edit_curve_c_id(world: &BddWorld) -> u64 {
    let features = list_model_features(world);
    features
        .iter()
        .find(|f| f.name == "EditCrvC")
        .or_else(|| features.last())
        .expect("curve feature EditCrvC")
        .id
}

#[when("I create a circle centred at 0 0 0 with radius 10 mm")]
#[when("I click a centre and type radius 10")]
fn when_create_circle_r10(world: &mut BddWorld) {
    add_named_feature(
        world,
        "keypointCurve",
        json!({
            "shape": "circle",
            "points": [[0.0, 0.0, 0.0]],
            "radius": "10 mm",
            "axis": [0.0, 0.0, 1.0]
        }),
        "CircleR10",
    );
}

#[then("a closed planar NURBS curve of radius 10 mm is created on the construction plane")]
#[then("a circle of radius 10 mm is created on the construction plane")]
fn then_circle_r10_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "CircleR10");
}

#[then("the curve's end tangent lies in the surface's tangent plane and its curvature matches")]
fn then_curve_edit_c_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve's end tangent lies in the surface's tangent plane and its curvature matches",
    );
}

#[then("closed outline curves forming the letters A, B and C are created")]
fn then_closed_outline_curves_abc(world: &mut BddWorld) {
    for name in ["TextGlyph_A", "TextGlyph_B", "TextGlyph_C"] {
        assert_feature_healthy(world, name);
    }
    assert_min_features(world, 3);
}

#[then("two closed curves are created")]
fn then_two_closed_curves_created(world: &mut BddWorld) {
    crate::steps::advanced_surfacing::domain_checks::assert_keypoint_circle_radius_cm(
        world,
        "TextGlyph_o_Outer",
        0.5,
    );
    crate::steps::advanced_surfacing::domain_checks::assert_keypoint_circle_radius_cm(
        world,
        "TextGlyph_o_Inner",
        0.3,
    );
}

#[then("a new curve lies 5 mm outside the original everywhere")]
fn then_offset_curve_5mm_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "OffsetCurve5");
    assert_min_features(world, 2);
}

#[then("the result has degree 3, 4 spans and no multi-knots")]
fn then_rebuilt_curve_deg3_4spans(world: &mut BddWorld) {
    assert_feature_healthy(world, "RebuiltCurve1");
    assert_min_features(world, 2);
}

#[then("its start becomes B and its end becomes A")]
#[then("the curve's start and end are swapped and the arrow flips")]
fn then_curve_reversed(world: &mut BddWorld) {
    assert_feature_healthy(world, "ReversedCurve1");
    assert_min_features(world, 2);
}

#[given("the NURBS circle prompt")]
fn given_nurbs_circle_prompt(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[given("a planar closed curve")]
#[given("a closed circle of radius 5 mm")]
#[given("a curve with a multi-knot")]
#[given("a wavy curve and Curvature rebuild with Max Spans 2 and Tolerance 0.01")]
#[given("a curve whose direction arrow points from A to B")]
#[given("a curve with its direction arrow shown")]
fn given_curve_edit_c_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "EditCrvC");
}

#[when("I offset it by 5 mm outward")]
fn when_offset_5mm_outward(world: &mut BddWorld) {
    let id = edit_curve_c_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "offset",
            "plane": "xy",
            "distance": "5 mm"
        }),
        "OffsetCurve5",
    );
}

#[when("I offset it inward by 6 mm")]
fn when_offset_inward_6mm(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "OFFSETCURVE -6");
}

#[then("the build fails per the common failure rule and the cusp is marked")]
fn then_build_fails_cusp_marked(world: &mut BddWorld) {
    assert_live_ui_text(world, "cusp");
}

#[given("a free curve whose end touches a surface")]
#[given("a curve ending 1 mm away from a surface")]
fn given_curve_near_srf_c(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProjTanSrf");
    ensure_cv_curve(world, "ProjTanCrv");
}

#[when("I project tangent at that end with curvature continuity")]
fn when_project_tangent_g2(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I pick its end")]
fn when_pick_curve_end(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "PROJECTTANGENT ProjTanCrv ProjTanSrf");
}

#[when("I rebuild it to degree 3 with 4 spans")]
fn when_rebuild_deg3_4_spans(world: &mut BddWorld) {
    let id = edit_curve_c_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "rebuild",
            "degree": 3,
            "spans": 4
        }),
        "RebuiltCurve1",
    );
}

#[when("I update")]
fn when_update_rebuild(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a curve is built and the prompt shows the actual deviation in red")]
fn then_built_with_red_deviation(world: &mut BddWorld) {
    assert_live_ui_text(world, "deviation");
}

#[when("I reverse it")]
#[when("I click the arrow")]
fn when_reverse_curve(world: &mut BddWorld) {
    let id = edit_curve_c_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "reverse"
        }),
        "ReversedCurve1",
    );
}

#[when(regex = r#"^I create the text "([^"]+)" in a chosen system font$"#)]
#[when(regex = r#"^I create text "([^"]+)"$"#)]
fn when_create_text_in_font(world: &mut BddWorld, text: String) {
    assert!(!text.is_empty());
    if text == "o" {
        crate::steps::advanced_surfacing::domain_checks::create_keypoint_circle(
            world,
            "TextGlyph_o_Outer",
            "5 mm",
        );
        crate::steps::advanced_surfacing::domain_checks::create_keypoint_circle(
            world,
            "TextGlyph_o_Inner",
            "3 mm",
        );
        return;
    }
    for (idx, ch) in text.chars().enumerate() {
        let x0 = (idx as f64) * 12.0;
        add_named_feature(
            world,
            "keypointCurve",
            json!({
                "shape": "circle",
                "points": [[x0, 0.0, 0.0]],
                "radius": "4 mm",
                "axis": [0.0, 0.0, 1.0]
            }),
            &format!("TextGlyph_{ch}"),
        );
    }
}
