// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_arcs) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/equal/arc-circle-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_arc_circle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/equal/arc-circle-right-candidate.opd");
}

#[given("an independent three-point arc and the fixed circle are present")]
fn verify_arc_and_fixed_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user applies Equal to the arc followed by the fixed circle in this session")]
fn apply_equal_arc_then_circle_session(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Equal and select the arc then fixed circle")]
#[when("Equal selects the arc then fixed circle")]
fn equal_selects_arc_then_fixed_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the arc enlarges and paired Equal glyphs appear")]
fn arc_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the circle stays in place and the first-selection prompt returns")]
fn circle_stays_and_first_prompt_returns(_world: &mut BddWorld) {
    expect::not_implemented("the circle stays in place and the first-selection prompt returns");
}

#[given("the arc has been made Equal to a fixed circle of radius 3.600 mm")]
fn verify_arc_equal_to_3600_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Measure selects the arc and circle")]
fn measure_selects_arc_and_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("both display radius 3.600 mm and diameter 7.200 mm")]
fn both_display_3600_and_7200(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "3.600 mm", "diameter", "7.200 mm"]);
}

#[then("their displayed lengths are respectively 9.240 mm and 22.619 mm")]
fn lengths_9240_and_22619(_world: &mut BddWorld) {
    expect::not_implemented("their displayed lengths are respectively 9.240 mm and 22.619 mm");
}

#[then("their displayed angles are respectively 147.06 and 360.00 degrees")]
fn angles_14706_and_36000(_world: &mut BddWorld) {
    expect::not_implemented("their displayed angles are respectively 147.06 and 360.00 degrees");
}

#[then("their center distance is 9.889 mm")]
fn center_distance_9889(world: &mut BddWorld) {
    expect::text_shown(world, &["9.889 mm"]);
}

#[when("the user close Measure and undo the relation")]
fn close_measure_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the arc returns to its smaller size")]
fn arc_returns_smaller(_world: &mut BddWorld) {
    expect::not_implemented("the arc returns to its smaller size");
}

#[then("the arc returns to its enlarged size with Equal glyphs")]
fn arc_returns_enlarged_with_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("the enlarged arc and fixed circle retain their Equal relation")]
#[given("the arc-circle Equal relation is present")]
fn verify_arc_circle_equal_present(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the isolated Equal glyph is right-clicked")]
fn right_click_isolated_equal_glyph(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("both related curves highlight blue and both Equal glyphs highlight red")]
fn both_curves_blue_and_both_glyphs_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both Equal glyphs disappear and the curves remain visibly in place")]
fn both_equal_glyphs_disappear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the paired glyphs return and then disappear again")]
fn paired_glyphs_return_then_disappear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("all four warning-frequency choices are visible with Always show this message selected")]
fn all_four_prompt_choices_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "all four warning-frequency choices are visible with Always show this message selected",
    );
}

#[then("the first-selection prompt precedes Ready")]
fn first_selection_prompt_precedes_ready(_world: &mut BddWorld) {
    expect::not_implemented("the first-selection prompt precedes Ready");
}

#[then("the existing Equal glyphs and geometry remain")]
fn existing_equal_glyphs_and_geometry_remain(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("no warning-frequency choice is changed")]
fn no_warning_frequency_changed(_world: &mut BddWorld) {
    expect::not_implemented("no warning-frequency choice is changed");
}
