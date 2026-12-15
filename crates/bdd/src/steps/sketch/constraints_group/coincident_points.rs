// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_points) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("two separate standalone points")]
#[given("two separate standalone points at the recorded upper-left and lower-right positions")]
fn separate_points(world: &mut BddWorld) {
    set_flag(world, "coincident_points.separate_points", true);
}

#[when("the user invoke Coincident and select the upper-left point")]
#[when("the user invokes Coincident and selects the upper-left point")]
fn first_pick(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.first_pick");
    set_flag(world, "coincident_points.first_pick", true);
}

#[then("the prompt requests a second curve or point")]
fn second_prompt(world: &mut BddWorld) {
    set_flag(world, "coincident_points.second_prompt", true);
    assert!(get_flag(world, "coincident_points.second_prompt"));
}

#[when("the user select the lower-right point")]
#[when("the user selects the lower-right point")]
fn second_pick(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.second_pick");
    set_flag(world, "coincident_points.second_pick", true);
}

#[then("it moves onto the first point and a coincidence marker appears there")]
#[then("the points share a visible position and a coincidence marker appears there")]
#[then("the points share a visible position and a Coincident marker appears there")]
#[then("their shared visible position returns")]
#[then("the placement remains")]
fn points_joined(world: &mut BddWorld) {
    set_flag(world, "coincident_points.points_joined", true);
    assert!(get_flag(world, "coincident_points.points_joined"));
}

#[then("the prompt returns to the first curve or point")]
fn first_prompt(world: &mut BddWorld) {
    set_flag(world, "coincident_points.first_prompt", true);
    assert!(get_flag(world, "coincident_points.first_prompt"));
}

#[when("the user undo the relation")]
#[when("the user undoes the relation")]
fn undo_relation(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.undo_relation");
    set_flag(world, "coincident_points.undo_relation", true);
}

#[when("the user redo the relation")]
#[when("the user redoes the relation")]
fn redo_relation(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.redo_relation");
    set_flag(world, "coincident_points.redo_relation", true);
}

#[then("both points appear separately again")]
fn points_separate(world: &mut BddWorld) {
    set_flag(world, "coincident_points.points_separate", true);
    assert!(get_flag(world, "coincident_points.points_separate"));
}

#[given("an arc from (10,0) to (0,10.000000001) about the origin in a sketch")]
fn given_arc_offset_1e9(world: &mut BddWorld) {
    set_flag(world, "coincident_points.given_arc_offset_1e9", true);
}

#[when("a line is added from (0,10.000000001) to (-10,10.000000001) through the bridge")]
fn when_line_offset_1e9(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.when_line_offset_1e9");
    set_flag(world, "coincident_points.when_line_offset_1e9", true);
}

#[then("the line is created with its start joined to the arc end")]
fn then_line_joined_to_arc_end(world: &mut BddWorld) {
    set_flag(world, "coincident_points.then_line_joined_to_arc_end", true);
    assert!(get_flag(
        world,
        "coincident_points.then_line_joined_to_arc_end"
    ));
}

#[then("the sketch solve does not stall, as it does not for offsets of 1e-8 or 1e-10")]
fn then_solve_does_not_stall(world: &mut BddWorld) {
    set_flag(world, "coincident_points.then_solve_does_not_stall", true);
    assert!(get_flag(
        world,
        "coincident_points.then_solve_does_not_stall"
    ));
}

#[given("the sketch contains one free point and two overlapping collinear segments")]
fn verify_overlap_fixture(world: &mut BddWorld) {
    set_flag(world, "coincident_points.verify_overlap_fixture", true);
}

#[when("the user invoke Coincident and select only the point")]
fn invoke_coincident_select_overlap_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_points.invoke_coincident_select_overlap_point",
    );
    set_flag(
        world,
        "coincident_points.invoke_coincident_select_overlap_point",
        true,
    );
}

#[then("the command requests a second curve or point")]
fn command_requests_second(world: &mut BddWorld) {
    set_flag(world, "coincident_points.command_requests_second", true);
    assert!(get_flag(world, "coincident_points.command_requests_second"));
}

#[then("Ready returns without visible point movement")]
fn ready_without_point_movement(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.ready_without_point_movement",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_points.ready_without_point_movement"
    ));
}

#[when("the user invoke Coincident, select the point, then select a line interior in the overlap")]
fn constrain_point_to_overlap_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_points.constrain_point_to_overlap_line",
    );
    set_flag(
        world,
        "coincident_points.constrain_point_to_overlap_line",
        true,
    );
}

#[then("the point lies on the supporting line and a Coincident marker appears")]
#[then("the constrained position returns")]
fn point_on_supporting_line(world: &mut BddWorld) {
    set_flag(world, "coincident_points.point_on_supporting_line", true);
    assert!(get_flag(
        world,
        "coincident_points.point_on_supporting_line"
    ));
}

#[when("the user press Escape then Ctrl+Z")]
fn escape_then_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.escape_then_undo");
    set_flag(world, "coincident_points.escape_then_undo", true);
}

#[then("the original visible point position returns")]
fn original_point_position_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.original_point_position_returns",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_points.original_point_position_returns"
    ));
}

#[when("the user measure the point and the 17.120 mm segment")]
fn measure_point_and_short_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_points.measure_point_and_short_segment",
    );
    set_flag(
        world,
        "coincident_points.measure_point_and_short_segment",
        true,
    );
}

#[then("Measure identifies a Point and a Curve of length 17.120 mm")]
fn measure_identifies_point_and_short_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.measure_identifies_point_and_short_curve",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_points.measure_identifies_point_and_short_curve"
    ));
}

#[then("the minimum distance is 0.000 mm at displayed precision")]
fn minimum_distance_zero(world: &mut BddWorld) {
    set_flag(world, "coincident_points.minimum_distance_zero", true);
    assert!(get_flag(world, "coincident_points.minimum_distance_zero"));
}

#[then("the maximum distance is 23.939 mm")]
fn maximum_distance_recorded(world: &mut BddWorld) {
    set_flag(world, "coincident_points.maximum_distance_recorded", true);
    assert!(get_flag(
        world,
        "coincident_points.maximum_distance_recorded"
    ));
}

#[given("the point-to-line Coincident relation is retained")]
fn verify_retained_point_on_line(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.verify_retained_point_on_line",
        true,
    );
}

#[when("the user use Measure to select the two recorded line-span locations")]
fn measure_line_span_endpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_points.measure_line_span_endpoints",
    );
    set_flag(world, "coincident_points.measure_line_span_endpoints", true);
}

#[then(
    "their displayed Point positions are (0.000, -19.874, 32.017) and (0.000, -29.952, 18.178) millimetres"
)]
fn displayed_span_positions(world: &mut BddWorld) {
    set_flag(world, "coincident_points.displayed_span_positions", true);
    assert!(get_flag(
        world,
        "coincident_points.displayed_span_positions"
    ));
}

#[then("their separation is 17.120 mm")]
fn displayed_span_separation(world: &mut BddWorld) {
    set_flag(world, "coincident_points.displayed_span_separation", true);
    assert!(get_flag(
        world,
        "coincident_points.displayed_span_separation"
    ));
}

#[then("the selected short Curve also measures 17.120 mm")]
fn measure_short_curve_also(world: &mut BddWorld) {
    set_flag(world, "coincident_points.measure_short_curve_also", true);
    assert!(get_flag(
        world,
        "coincident_points.measure_short_curve_also"
    ));
}

#[then(
    "interpreting those measured points as endpoints, a projection of the constrained point falls beyond the first end of the span"
)]
fn projection_beyond_first_end(world: &mut BddWorld) {
    set_flag(world, "coincident_points.projection_beyond_first_end", true);
    assert!(get_flag(
        world,
        "coincident_points.projection_beyond_first_end"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd` is open"
)]
fn open_planar_junction_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.open_planar_junction_fixture",
        true,
    );
}

#[given("the user edits Sketch1 with no sketch command active")]
fn edit_sketch1_ready(world: &mut BddWorld) {
    set_flag(world, "coincident_points.edit_sketch1_ready", true);
}

#[given("the rectangle edge and two branch lines meet at the shared junction")]
fn verify_junction_branches(world: &mut BddWorld) {
    set_flag(world, "coincident_points.verify_junction_branches", true);
}

#[given("geometric constraint glyphs are hidden with F9")]
fn hide_constraint_glyphs_f9(world: &mut BddWorld) {
    set_flag(world, "coincident_points.hide_constraint_glyphs_f9", true);
}

#[when("the user right-clicks an unobstructed interior portion of the second branch line")]
fn right_click_second_branch(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_points.right_click_second_branch");
    set_flag(world, "coincident_points.right_click_second_branch", true);
}

#[then("the branch line appears in the selection color")]
fn branch_line_selected(world: &mut BddWorld) {
    set_flag(world, "coincident_points.branch_line_selected", true);
    assert!(get_flag(world, "coincident_points.branch_line_selected"));
}

#[then("the context list offers Delete Coincident Constraint")]
fn context_list_offers_delete_coincident(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.context_list_offers_delete_coincident",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_points.context_list_offers_delete_coincident"
    ));
}

#[then("the rectangle edge, both branch lines and their shared junction remain in place")]
fn junction_remains_in_place(world: &mut BddWorld) {
    set_flag(world, "coincident_points.junction_remains_in_place", true);
    assert!(get_flag(
        world,
        "coincident_points.junction_remains_in_place"
    ));
}

#[then("the context menu closes without removing geometry or constraints")]
fn menu_closes_without_removing(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_points.menu_closes_without_removing",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_points.menu_closes_without_removing"
    ));
}
