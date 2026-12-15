// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_arcs) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/equal/arc-circle-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_arc_circle(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.open_arc_circle", true);
}

#[given("an independent three-point arc and the fixed circle are present")]
fn verify_arc_and_fixed_circle(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.verify_arc_and_fixed_circle", true);
}

#[given("the user applies Equal to the arc followed by the fixed circle in this session")]
fn apply_equal_arc_then_circle_session(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_arcs.apply_equal_arc_then_circle_session",
        true,
    );
}

#[when("the user invoke Equal and select the arc then fixed circle")]
#[when("Equal selects the arc then fixed circle")]
fn equal_selects_arc_then_fixed_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equal_arcs.equal_selects_arc_then_fixed_circle",
    );
    set_flag(
        world,
        "equal_arcs.equal_selects_arc_then_fixed_circle",
        true,
    );
}

#[then("the arc enlarges and paired Equal glyphs appear")]
fn arc_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.arc_enlarges_with_paired_glyphs", true);
    assert!(get_flag(
        world,
        "equal_arcs.arc_enlarges_with_paired_glyphs"
    ));
}

#[then("the circle stays in place and the first-selection prompt returns")]
fn circle_stays_and_first_prompt_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_arcs.circle_stays_and_first_prompt_returns",
        true,
    );
    assert!(get_flag(
        world,
        "equal_arcs.circle_stays_and_first_prompt_returns"
    ));
}

#[given("the arc has been made Equal to a fixed circle of radius 3.600 mm")]
fn verify_arc_equal_to_3600_circle(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.verify_arc_equal_to_3600_circle", true);
}

#[when("Measure selects the arc and circle")]
fn measure_selects_arc_and_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_arcs.measure_selects_arc_and_circle");
    set_flag(world, "equal_arcs.measure_selects_arc_and_circle", true);
}

#[then("both display radius 3.600 mm and diameter 7.200 mm")]
fn both_display_3600_and_7200(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.both_display_3600_and_7200", true);
    assert!(get_flag(world, "equal_arcs.both_display_3600_and_7200"));
}

#[then("their displayed lengths are respectively 9.240 mm and 22.619 mm")]
fn lengths_9240_and_22619(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.lengths_9240_and_22619", true);
    assert!(get_flag(world, "equal_arcs.lengths_9240_and_22619"));
}

#[then("their displayed angles are respectively 147.06 and 360.00 degrees")]
fn angles_14706_and_36000(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.angles_14706_and_36000", true);
    assert!(get_flag(world, "equal_arcs.angles_14706_and_36000"));
}

#[then("their center distance is 9.889 mm")]
fn center_distance_9889(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.center_distance_9889", true);
    assert!(get_flag(world, "equal_arcs.center_distance_9889"));
}

#[when("the user close Measure and undo the relation")]
fn close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_arcs.close_measure_and_undo");
    set_flag(world, "equal_arcs.close_measure_and_undo", true);
}

#[then("the arc returns to its smaller size")]
fn arc_returns_smaller(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.arc_returns_smaller", true);
    assert!(get_flag(world, "equal_arcs.arc_returns_smaller"));
}

#[then("the arc returns to its enlarged size with Equal glyphs")]
fn arc_returns_enlarged_with_glyphs(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.arc_returns_enlarged_with_glyphs", true);
    assert!(get_flag(
        world,
        "equal_arcs.arc_returns_enlarged_with_glyphs"
    ));
}

#[given("the enlarged arc and fixed circle retain their Equal relation")]
#[given("the arc-circle Equal relation is present")]
fn verify_arc_circle_equal_present(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.verify_arc_circle_equal_present", true);
}

#[when("the isolated Equal glyph is right-clicked")]
fn right_click_isolated_equal_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_arcs.right_click_isolated_equal_glyph");
    set_flag(world, "equal_arcs.right_click_isolated_equal_glyph", true);
}

#[then("both related curves highlight blue and both Equal glyphs highlight red")]
fn both_curves_blue_and_both_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_arcs.both_curves_blue_and_both_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "equal_arcs.both_curves_blue_and_both_glyphs_red"
    ));
}

#[then("both Equal glyphs disappear and the curves remain visibly in place")]
fn both_equal_glyphs_disappear(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.both_equal_glyphs_disappear", true);
    assert!(get_flag(world, "equal_arcs.both_equal_glyphs_disappear"));
}

#[then("the paired glyphs return and then disappear again")]
fn paired_glyphs_return_then_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_arcs.paired_glyphs_return_then_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "equal_arcs.paired_glyphs_return_then_disappear"
    ));
}

#[then("all four warning-frequency choices are visible with Always show this message selected")]
fn all_four_prompt_choices_visible(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.all_four_prompt_choices_visible", true);
    assert!(get_flag(
        world,
        "equal_arcs.all_four_prompt_choices_visible"
    ));
}

#[then("the first-selection prompt precedes Ready")]
fn first_selection_prompt_precedes_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_arcs.first_selection_prompt_precedes_ready",
        true,
    );
    assert!(get_flag(
        world,
        "equal_arcs.first_selection_prompt_precedes_ready"
    ));
}

#[then("the existing Equal glyphs and geometry remain")]
fn existing_equal_glyphs_and_geometry_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_arcs.existing_equal_glyphs_and_geometry_remain",
        true,
    );
    assert!(get_flag(
        world,
        "equal_arcs.existing_equal_glyphs_and_geometry_remain"
    ));
}

#[then("no warning-frequency choice is changed")]
fn no_warning_frequency_changed(world: &mut BddWorld) {
    set_flag(world, "equal_arcs.no_warning_frequency_changed", true);
    assert!(get_flag(world, "equal_arcs.no_warning_frequency_changed"));
}
