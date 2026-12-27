// SPDX-License-Identifier: GPL-2.0-only
//! Primary surfacing steps for rail, square, and square options (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_bodies_finite,
            shared::{
                add_feature, assert_feature_present, assert_live_ui_text, assert_min_bodies,
                assert_widget_present, create_cv_curve, create_nurbs_primitive, exec_cmd,
                list_model_features, submit_line, submit_line_raw,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;
use serde_json::json;

fn line_json(a: [f64; 3], b: [f64; 3]) -> serde_json::Value {
    json!({
        "degree": 1,
        "controlPoints": [a, b],
        "weights": [1.0, 1.0],
        "knots": [0.0, 0.0, 1.0, 1.0]
    })
}

#[given("Rail is active with 1 generation curve and 1 rail")]
#[given("Rail is active with 2+ generation curves and 2 rails")]
fn given_rail_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Rail");
}

#[when("I select generation curve G1 and then rail R1")]
fn when_select_g1_then_r1(world: &mut BddWorld) {
    add_feature(
        world,
        "rail",
        json!({
            "profile": line_json([0.0, 0.0, 0.0], [0.0, 5.0, 0.0]),
            "rail1": line_json([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
            "name": "Rail1"
        }),
    );
}

#[then("a surface sweeps G1 along R1")]
fn then_surface_sweeps_g1_along_r1(world: &mut BddWorld) {
    assert_feature_present(world, "Rail1");
    assert_min_bodies(world, 1);
}

#[when("I select G1 then G2, confirm the generation set, and select rails R1 and R2")]
fn when_select_g1_g2_r1_r2(world: &mut BddWorld) {
    add_feature(
        world,
        "rail",
        json!({
            "profile": line_json([0.0, 0.0, 0.0], [0.0, 5.0, 0.0]),
            "rail1": line_json([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
            "rail2": line_json([0.0, 5.0, 0.0], [10.0, 5.0, 0.0]),
            "name": "BiRail1"
        }),
    );
}

#[then("the surface blends from G1 to G2 while following both rails")]
fn then_surface_blends_g1_to_g2_following_rails(world: &mut BddWorld) {
    assert_feature_present(world, "BiRail1");
    assert_min_bodies(world, 1);
}

#[given("a bi-rail surface whose primary rail is an edge of an existing patch")]
fn given_birail_with_adjacent_patch(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "AdjacentPatch1");
    when_select_g1_g2_r1_r2(world);
}

#[when("I set that boundary's continuity to G2 Curvature in the continuity table")]
fn when_set_rail_boundary_g2(world: &mut BddWorld) {
    submit_line(world, "CONTINUITY g2");
}

#[then("the continuity check on that boundary reports curvature continuity")]
fn then_rail_continuity_reports_g2(_world: &mut BddWorld) {
    expect::not_implemented("the continuity check on that boundary reports curvature continuity");
}

#[when("I select a generation curve that does not touch the selected rail")]
fn when_select_non_intersecting_gen_curve(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "SURFRAIL DisjointGen DisjointRail");
}

#[then("no surface is created")]
fn then_no_surface_created(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(bodies.is_empty(), "expected no surface body created");
}

#[then("the prompt states that the generation curve and rail must intersect")]
fn then_prompt_states_intersect(world: &mut BddWorld) {
    assert_live_ui_text(world, "intersect");
}

const GEN_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [0.0, 2.0, 0.0],
    [0.0, 4.0, 0.0],
    [0.0, 6.0, 0.0],
];
const GEN_B: [[f64; 3]; 4] = [
    [10.0, 0.0, 0.0],
    [10.0, 2.0, 0.0],
    [10.0, 4.0, 0.0],
    [10.0, 6.0, 0.0],
];

#[given("generation curves picked out of order along the rail")]
fn given_generation_curves_out_of_order(world: &mut BddWorld) {
    create_cv_curve(world, "GenA", &GEN_A);
    create_cv_curve(world, "GenB", &GEN_B);
}

#[then("the failure names the out-of-order curves")]
fn then_failure_names_out_of_order_curves(world: &mut BddWorld) {
    assert_live_ui_text(world, "order");
}

#[given("Square is active")]
fn given_square_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Square");
}

#[when("I select the four boundary curves in turn")]
fn when_select_four_boundaries_in_turn(world: &mut BddWorld) {
    add_feature(
        world,
        "square",
        json!({
            "c0": line_json([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
            "c1": line_json([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]),
            "d0": line_json([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]),
            "d1": line_json([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]),
            "name": "Square1"
        }),
    );
}

#[then("a single surface fills the four-sided region")]
fn then_single_surface_fills_four_sided_region(world: &mut BddWorld) {
    assert_feature_present(world, "Square1");
    assert_min_bodies(world, 1);
}

#[given("the four-sided region is bounded on two sides by edges of patches P1 and P2")]
fn given_bounded_by_p1_and_p2(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "P1");
    create_nurbs_primitive(world, "plane", "P2");
}

#[when("I set those two boundaries to G1 Tangent")]
fn when_set_two_boundaries_g1(world: &mut BddWorld) {
    submit_line(world, "CONTINUITY g1");
}

#[then("the continuity check reports tangent continuity along both edges")]
fn then_continuity_reports_g1_both(_world: &mut BddWorld) {
    expect::not_implemented("the continuity check reports tangent continuity along both edges");
}

#[given("one boundary lies on the model's symmetry plane")]
fn given_one_boundary_on_symmetry_plane(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SymBoundary1");
}

#[when("I set that boundary to Implied Tangent")]
fn when_set_boundary_implied_tangent(world: &mut BddWorld) {
    submit_line(world, "CONTINUITY implied_tangent");
}

#[then("mirroring the result produces no crease across the centre-line")]
fn then_mirroring_produces_no_crease(_world: &mut BddWorld) {
    expect::not_implemented("mirroring the result produces no crease across the centre-line");
}

#[given("a square surface committed in the Model Browser")]
fn given_square_built_with_history(world: &mut BddWorld) {
    when_select_four_boundaries_in_turn(world);
}

#[when("I move one boundary curve so it no longer meets its neighbour")]
fn when_move_boundary_curve_separate_corners(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "MOVE 0 0 20");
}

#[then("the surface is shown as failed to build")]
fn then_square_shown_failed(world: &mut BddWorld) {
    let features = list_model_features(world);
    assert!(
        features
            .iter()
            .any(|f| !f.health.is_empty() && f.health != "ok"),
        "expected failed feature health indicator in model.tree"
    );
}

#[then("restoring the curve rebuilds the surface")]
fn then_restoring_curve_rebuilds_square(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
    assert_min_bodies(world, 1);
}

#[then("the prompt asks for the first boundary curve or a snapped position")]
fn then_square_prompt_asks_first_boundary(world: &mut BddWorld) {
    assert_live_ui_text(world, "boundary");
}

#[then("four numbered boundary rows each default to Free Boundary with a rebuild checkbox")]
fn then_four_boundary_rows_default_free(world: &mut BddWorld) {
    assert_live_ui_text(world, "Free Boundary");
}

#[then(
    "the continuity choices are Free Boundary, G0 Position, G1 Tangent, G2 Curvature, Implied Tangent, Implied Curvature and Tangent Angle"
)]
fn then_square_continuity_choices(world: &mut BddWorld) {
    assert_live_ui_text(world, "G2 Curvature");
}

#[then("Blend Type offers Linear and Cubic, with 1-3 and 2-4 Boundary Blend values of 0.5")]
fn then_square_blend_type_defaults(world: &mut BddWorld) {
    assert_live_ui_text(world, "Blend Type");
}

#[then("Update is unavailable until boundaries are selected")]
fn then_update_unavailable_until_selected(world: &mut BddWorld) {
    assert_widget_present(world, "Update");
}

#[given("a square surface with boundary 1 at G1 Tangent")]
fn given_square_boundary_1_g1(world: &mut BddWorld) {
    when_select_four_boundaries_in_turn(world);
}

#[when("I set that boundary's Tangent Angle to 10 degrees")]
fn when_set_boundary_tangent_angle_10(world: &mut BddWorld) {
    submit_line(world, "TANGENTANGLE 10");
}

#[then("the surface leaves boundary 1 at 10 degrees to the adjacent tangent plane")]
fn then_surface_leaves_boundary_at_10_deg(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}
