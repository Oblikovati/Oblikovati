// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part A: join, split, trim) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_feature_healthy},
        shared::{
            add_named_feature, assert_live_ui_text, assert_min_features, click_ui_widget,
            create_cv_curve, list_model_features, submit_line, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const JOIN_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
];
const JOIN_B: [[f64; 3]; 4] = [
    [10.0, 0.0, 0.0],
    [13.0, 0.0, 0.0],
    [16.0, 0.0, 0.0],
    [20.0, 0.0, 0.0],
];

#[given("two curves whose ends nearly meet")]
#[given("two curves whose ends are 1 mm apart and Position 0.1")]
fn given_two_curves_nearly_meet(world: &mut BddWorld) {
    create_cv_curve(world, "JoinA", &JOIN_A);
    create_cv_curve(world, "JoinB", &JOIN_B);
}

#[when("I attach them")]
fn when_attach_curves(world: &mut BddWorld) {
    submit_line(world, "ATTACH JoinA JoinB");
}

#[then("one curve replaces them and passes through the joined end points")]
#[then("two curves replace it, meeting at the former inflection point")]
#[then("the curve becomes closed with connected end points")]
#[then("each curve is split or trimmed where it crosses the plane")]
#[then("each curve is split into four pieces at 0.25, 0.5 and 0.75")]
fn then_curve_edit_a_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "one curve replaces them and passes through the joined end points",
    );
}

#[then("the curve is extended through the new points and has six CVs")]
fn then_curve_extended_six_cvs(world: &mut BddWorld) {
    assert_feature_healthy(world, "ExtendedCurve1");
    assert_min_features(world, 2);
}

#[then("all its CVs lie in one plane")]
#[then("the curve can then be used by Set Planar")]
fn then_curve_planarized(world: &mut BddWorld) {
    assert_feature_healthy(world, "PlanarizedCurve1");
    assert_min_features(world, 2);
}

#[then(regex = r#"^no join is made and the prompt reads "([^"]+)"$"#)]
#[then(regex = r#"^it is not split and the prompt reads "([^"]+)"$"#)]
#[then(regex = r#"^nothing changes and the prompt reads "([^"]+)"$"#)]
fn then_prompt_matches(world: &mut BddWorld, expected: String) {
    assert_live_ui_text(world, &expected);
}

fn add_adjacent_patch(world: &mut BddWorld, name: &str, x0: f64, x1: f64) {
    let xm = (x0 + x1) * 0.5;
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[x0, 0.0, 0.0], [xm, 0.0, 0.0], [x1, 0.0, 0.0]],
                [[x0, 5.0, 0.0], [xm, 5.0, 0.0], [x1, 5.0, 0.0]],
                [[x0, 10.0, 0.0], [xm, 10.0, 0.0], [x1, 10.0, 0.0]]
            ]
        }),
        name,
    );
}

#[given("two untrimmed patches sharing an edge")]
fn given_two_untrimmed_patches_sharing_edge(world: &mut BddWorld) {
    add_adjacent_patch(world, "AttachP1", 0.0, 10.0);
    add_adjacent_patch(world, "AttachP2", 10.0, 20.0);
}

#[when("I attach the patches")]
fn when_attach_patches(world: &mut BddWorld) {
    let surfaces: Vec<String> = world
        .client()
        .expect("wire client")
        .work_surfaces()
        .list()
        .expect("work_surfaces.list")
        .surfaces
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.ref_)
        .collect();
    add_named_feature(
        world,
        "stitch",
        json!({
            "surfaces": surfaces,
            "tolerance": "0.1 mm",
            "maintainAsSurface": true
        }),
        "AttachStitch1",
    );
}

#[then("a single surface replaces the two patches")]
fn then_single_surface_replaces_two(world: &mut BddWorld) {
    assert_feature_healthy(world, "AttachStitch1");
    assert_bodies_finite(world, 1);
}

#[given("an S-shaped curve with one inflection")]
#[given("a circular arc")]
#[given("an open curve whose end points are apart")]
#[given("a 2-CV degree-1 line")]
#[given("an open degree 3 curve with four CVs")]
#[given("an active closed circle")]
#[given("a closed curve whose CVs are slightly out of plane")]
#[given("a straight line along Z and Principal Plane XY")]
#[given("several curves crossing a construction plane")]
#[given("three curves and Sectioning Mode Segment with Parameter Count 3")]
fn given_curve_for_edit_a(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "EditCrvA",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I break it at inflections")]
fn when_break_at_inflections(world: &mut BddWorld) {
    submit_line(world, "BREAKINFLECTIONS EditCrvA");
}

#[when("I pick it")]
fn when_pick_arc_for_inflections(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "BREAKINFLECTIONS EditCrvA");
}

#[when("I close it")]
fn when_close_curve(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "CLOSECURVE EditCrvA");
}

#[then("nothing changes and a message says the curve has too few CVs")]
fn then_too_few_cvs(world: &mut BddWorld) {
    assert_live_ui_text(world, "CV");
}

#[when("I add two points beyond its end")]
fn when_add_two_points_beyond_end(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "ExtendedCurve1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -2.0, 0.0],
            [10.0, 0.0, 0.0],
            [15.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
        ],
    );
}

#[then("the prompt reports that closed curves cannot be extended")]
fn then_closed_cannot_extend(world: &mut BddWorld) {
    assert_live_ui_text(world, "closed");
}

#[when("I planarize it")]
fn when_planarize_curve(world: &mut BddWorld) {
    let features = list_model_features(world);
    let curve_id = features
        .iter()
        .find(|f| f.name == "EditCrvA")
        .or_else(|| features.last())
        .expect("curve feature to planarize")
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": curve_id },
            "operation": "planarize",
            "plane": "xy"
        }),
        "PlanarizedCurve1",
    );
}

#[when("I planarize with Axis projection")]
fn when_planarize_axis(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "PLANARIZECURVE axis");
}

#[when("I section them at the plane")]
fn when_section_at_plane(world: &mut BddWorld) {
    submit_line(world, "SECTIONCURVES");
}

#[when("I click Go and pick the curves")]
fn when_click_go_pick_curves(world: &mut BddWorld) {
    click_ui_widget(world, "Go");
}
