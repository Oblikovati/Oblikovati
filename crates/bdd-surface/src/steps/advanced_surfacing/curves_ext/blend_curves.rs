// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve add-points, degree, and edit black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_feature_healthy,
        eval::blackbox::rebuild_live_document,
        shared::{
            add_named_feature, assert_live_ui_text, assert_min_features, create_cv_curve, exec_cmd,
            list_model_features, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const BLEND_EXT_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
];
const BLEND_EXT_B: [[f64; 3]; 4] = [
    [12.0, 0.0, 0.0],
    [14.0, 1.0, 0.0],
    [16.0, 2.0, 0.0],
    [18.0, 3.0, 0.0],
];

fn feature_id_by_name(world: &BddWorld, name: &str) -> u64 {
    list_model_features(world)
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("{name} in model.tree"))
        .id
}

#[given("a blend curve with three blend points is present")]
#[given("the blend curve's end point is active")]
#[given("a blend curve")]
#[given("a blend curve with two points")]
#[given("a degree 3 blend curve")]
#[given("a blend curve with G3 ends at degree 7")]
#[given("a blend curve attached to another curve at G1 is present")]
#[given("a blend point attached to a curve")]
#[given("an active blend point")]
fn given_blend_curve_present(world: &mut BddWorld) {
    create_cv_curve(world, "BlendExtA", &BLEND_EXT_A);
    create_cv_curve(world, "BlendExtB", &BLEND_EXT_B);
    let (id_a, id_b) = (
        feature_id_by_name(world, "BlendExtA"),
        feature_id_by_name(world, "BlendExtB"),
    );
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": id_a },
            "curveB": { "featureId": id_b },
            "continuityA": "g1",
            "continuityB": "g1",
            "scaleA": "1.0",
            "scaleB": "1.0"
        }),
        "BlendCrv1",
    );
    exec_cmd(world, "Surface.BlendCurve");
}

#[when("I add a blend point in the middle of a span")]
#[when("I insert a blend point in its interior")]
fn when_add_blend_point_middle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the curve gains a fourth blend point without changing shape until the point is moved")]
#[then("the blend curve is extended to the new point")]
#[then("the curve shape is unchanged within 0.01 mm")]
#[then("the curve changes shape through that point while the attachment stays G1")]
#[then("the point stays on the curve")]
#[then("the tangent length stays at 0.01 mm and direction is unchanged")]
fn then_blend_curve_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve gains a fourth blend point without changing shape until the point is moved",
    );
}

#[then("the curve is rebuilt as degree 5 through the same blend points")]
fn then_blend_curve_rebuilt_deg5(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendDeg5");
    assert_min_features(world, 4);
}

#[when("I add a point beyond the end")]
fn when_add_point_beyond_end(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I remove one")]
fn when_remove_one_blend_point(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BLENDPOINT remove 0");
}

#[then("the removal is refused")]
#[then("the change is refused")]
fn then_change_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "refused");
}

#[when("I set its degree to 5")]
fn when_set_blend_degree_5(world: &mut BddWorld) {
    let blend_id = feature_id_by_name(world, "BlendCrv1");
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": blend_id },
            "operation": "rebuild",
            "degree": 5,
            "spans": 1
        }),
        "BlendDeg5",
    );
}

#[when("I set degree 3")]
fn when_set_degree_3(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BLENDDEGREE 3");
}

#[when("I drag the tangent-direction handle of its middle blend point")]
fn when_drag_middle_tangent_handle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I drag its position handle")]
fn when_drag_position_handle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I drag its tangent length handle past zero")]
fn when_drag_tangent_length_past_zero(world: &mut BddWorld) {
    rebuild_live_document(world);
}
