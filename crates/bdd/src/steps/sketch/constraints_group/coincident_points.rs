// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_points) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two separate standalone points")]
#[given("two separate standalone points at the recorded upper-left and lower-right positions")]
fn separate_points(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Coincident and select the upper-left point")]
#[when("the user invokes Coincident and selects the upper-left point")]
fn first_pick(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the prompt requests a second curve or point")]
fn second_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests a second curve or point");
}

#[when("the user select the lower-right point")]
#[when("the user selects the lower-right point")]
fn second_pick(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("it moves onto the first point and a coincidence marker appears there")]
#[then("the points share a visible position and a coincidence marker appears there")]
#[then("the points share a visible position and a Coincident marker appears there")]
#[then("their shared visible position returns")]
#[then("the placement remains")]
fn points_joined(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the prompt returns to the first curve or point")]
fn first_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the prompt returns to the first curve or point");
}

#[when("the user undo the relation")]
#[when("the user undoes the relation")]
fn undo_relation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user redo the relation")]
#[when("the user redoes the relation")]
fn redo_relation(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("both points appear separately again")]
fn points_separate(_world: &mut BddWorld) {
    expect::not_implemented("both points appear separately again");
}

#[given("an arc from (10,0) to (0,10.000000001) about the origin in a sketch")]
fn given_arc_offset_1e9(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("a line is added from (0,10.000000001) to (-10,10.000000001) through the bridge")]
fn when_line_offset_1e9(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the line is created with its start joined to the arc end")]
fn then_line_joined_to_arc_end(_world: &mut BddWorld) {
    expect::not_implemented("the line is created with its start joined to the arc end");
}

#[then("the sketch solve does not stall, as it does not for offsets of 1e-8 or 1e-10")]
fn then_solve_does_not_stall(_world: &mut BddWorld) {
    expect::not_implemented(
        "the sketch solve does not stall, as it does not for offsets of 1e-8 or 1e-10",
    );
}

#[given("the sketch contains one free point and two overlapping collinear segments")]
fn verify_overlap_fixture(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Coincident and select only the point")]
fn invoke_coincident_select_overlap_point(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the command requests a second curve or point")]
fn command_requests_second(_world: &mut BddWorld) {
    expect::not_implemented("the command requests a second curve or point");
}

#[then("Ready returns without visible point movement")]
fn ready_without_point_movement(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns without visible point movement");
}

#[when("the user invoke Coincident, select the point, then select a line interior in the overlap")]
fn constrain_point_to_overlap_line(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the point lies on the supporting line and a Coincident marker appears")]
#[then("the constrained position returns")]
fn point_on_supporting_line(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user press Escape then Ctrl+Z")]
fn escape_then_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the original visible point position returns")]
fn original_point_position_returns(_world: &mut BddWorld) {
    expect::not_implemented("the original visible point position returns");
}

#[when("the user measure the point and the 17.120 mm segment")]
fn measure_point_and_short_segment(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("Measure identifies a Point and a Curve of length 17.120 mm")]
fn measure_identifies_point_and_short_curve(_world: &mut BddWorld) {
    expect::not_implemented("Measure identifies a Point and a Curve of length 17.120 mm");
}

#[then("the minimum distance is 0.000 mm at displayed precision")]
fn minimum_distance_zero(_world: &mut BddWorld) {
    expect::not_implemented("the minimum distance is 0.000 mm at displayed precision");
}

#[then("the maximum distance is 23.939 mm")]
fn maximum_distance_recorded(world: &mut BddWorld) {
    expect::text_shown(world, &["23.939 mm"]);
}

#[given("the point-to-line Coincident relation is retained")]
fn verify_retained_point_on_line(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user use Measure to select the two recorded line-span locations")]
fn measure_line_span_endpoints(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then(
    "their displayed Point positions are (0.000, -19.874, 32.017) and (0.000, -29.952, 18.178) millimetres"
)]
fn displayed_span_positions(_world: &mut BddWorld) {
    expect::not_implemented(
        "their displayed Point positions are (0.000, -19.874, 32.017) and (0.000, -29.952, 18.178) millimetres",
    );
}

#[then("their separation is 17.120 mm")]
fn displayed_span_separation(_world: &mut BddWorld) {
    expect::not_implemented("their separation is 17.120 mm");
}

#[then("the selected short Curve also measures 17.120 mm")]
fn measure_short_curve_also(_world: &mut BddWorld) {
    expect::not_implemented("the selected short Curve also measures 17.120 mm");
}

#[then(
    "interpreting those measured points as endpoints, a projection of the constrained point falls beyond the first end of the span"
)]
fn projection_beyond_first_end(_world: &mut BddWorld) {
    expect::not_implemented(
        "interpreting those measured points as endpoints, a projection of the constrained point falls beyond the first end of the span",
    );
}

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd` is open"
)]
fn open_planar_junction_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd",
    );
}

#[given("the user edits Sketch1 with no sketch command active")]
fn edit_sketch1_ready(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the rectangle edge and two branch lines meet at the shared junction")]
fn verify_junction_branches(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("geometric constraint glyphs are hidden with F9")]
fn hide_constraint_glyphs_f9(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f9(world);
    }
    common::set_all_glyphs(world, false);
}

#[when("the user right-clicks an unobstructed interior portion of the second branch line")]
fn right_click_second_branch(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the branch line appears in the selection color")]
fn branch_line_selected(_world: &mut BddWorld) {
    expect::not_implemented("the branch line appears in the selection color");
}

#[then("the context list offers Delete Coincident Constraint")]
fn context_list_offers_delete_coincident(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete Coincident Constraint"]);
}

#[then("the rectangle edge, both branch lines and their shared junction remain in place")]
fn junction_remains_in_place(_world: &mut BddWorld) {
    expect::not_implemented(
        "the rectangle edge, both branch lines and their shared junction remain in place",
    );
}

#[then("the context menu closes without removing geometry or constraints")]
fn menu_closes_without_removing(_world: &mut BddWorld) {
    expect::not_implemented("the context menu closes without removing geometry or constraints");
}
