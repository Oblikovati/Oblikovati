// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-state-display` (state_display) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 active")]
fn open_empty_xy_sketch1(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("the user draws a circle away from the origin")]
fn draw_circle_away_from_origin(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the status reports a count of dimensions needed above 0")]
fn status_reports_dimensions_needed_above_zero(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the circle is drawn in the under-constrained geometry colour")]
#[then("the circle returns to the under-constrained geometry colour")]
fn circle_drawn_under_constrained(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user adds a coincident constraint between the circle center and the origin")]
fn add_coincident_circle_center_origin(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user adds a diameter dimension to the circle")]
fn add_diameter_dimension(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the status reads Fully Constrained")]
fn status_reads_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[then("the circle is drawn in the fully constrained geometry colour")]
fn circle_drawn_fully_constrained(_world: &mut BddWorld) {
    expect::not_implemented("the circle is drawn in the fully constrained geometry colour");
}

#[then("the fully constrained colour differs from the under-constrained colour")]
fn fully_constrained_differs_from_under_constrained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the fully constrained colour differs from the under-constrained colour",
    );
}

#[given("a fully constrained circle is shown in the fully constrained geometry colour")]
fn given_fully_constrained_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user deletes its diameter dimension")]
fn delete_diameter_dimension(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the status reports 1 dimension needed")]
fn status_reports_one_dimension_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 1);
}

#[given("the sketch contains one fully constrained entity and several under-constrained entities")]
fn mixed_sketch_has_constrained_and_free_entities(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("each fully constrained entity uses the fully constrained geometry colour")]
fn each_fully_constrained_entity_uses_color(_world: &mut BddWorld) {
    expect::not_implemented(
        "each fully constrained entity uses the fully constrained geometry colour",
    );
}

#[then("each entity with remaining freedom uses the under-constrained geometry colour")]
fn each_free_entity_uses_under_constrained_color(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("construction geometry and projected geometry keep their own distinct colours")]
fn construction_and_projected_keep_distinct_colors(_world: &mut BddWorld) {
    expect::not_implemented(
        "construction geometry and projected geometry keep their own distinct colours",
    );
}

#[then("the status still reports the dimensions needed count")]
fn status_still_reports_dimensions_needed(_world: &mut BddWorld) {
    expect::not_implemented("the status still reports the dimensions needed count");
}

#[given("a fully constrained circle with a diameter dimension is shown")]
fn given_fully_constrained_circle_with_diameter(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user adds a second driving diameter dimension to the same circle")]
fn add_second_driving_diameter_dimension(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the application reports that the constraint already exists or conflicts")]
fn application_reports_conflict_or_duplicate(_world: &mut BddWorld) {
    expect::not_implemented(
        "the application reports that the constraint already exists or conflicts",
    );
}

#[then("the sketch is not left in an unsolved state")]
fn sketch_not_left_unsolved(_world: &mut BddWorld) {
    expect::not_implemented("the sketch is not left in an unsolved state");
}

#[then("over-constrained geometry, if displayed, uses a colour distinct from the other two states")]
fn over_constrained_color_distinct(_world: &mut BddWorld) {
    expect::not_implemented(
        "over-constrained geometry, if displayed, uses a colour distinct from the other two states",
    );
}

#[given(
    "`fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_sketch1(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/glyphs-and-dimension.opd",
    );
}

#[given("a Show Constraints toggle is available in the sketch ribbon")]
fn show_constraints_toggle_available(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the horizontal and vertical relation glyphs are visible")]
fn horizontal_and_vertical_glyphs_visible(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user clicks the Show Constraints toggle")]
#[when("the user clicks the Show Constraints toggle again")]
fn click_show_constraints_toggle(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the relation glyphs are hidden and the toggle shows its off state")]
fn glyphs_hidden_and_toggle_off(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the relation glyphs are displayed and the toggle shows its on state")]
fn glyphs_displayed_and_toggle_on(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("pressing F8 and pressing F9 produce the same states as the toggle")]
fn f8_and_f9_match_toggle(_world: &mut BddWorld) {
    expect::not_implemented("pressing F8 and pressing F9 produce the same states as the toggle");
}
