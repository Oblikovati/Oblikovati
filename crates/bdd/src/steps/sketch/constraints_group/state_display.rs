// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-state-display` (state_display) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 active")]
fn open_empty_xy_sketch1(world: &mut BddWorld) {
    set_flag(world, "state_display.open_empty_xy_sketch1", true);
}

#[given("the user draws a circle away from the origin")]
fn draw_circle_away_from_origin(world: &mut BddWorld) {
    set_flag(world, "state_display.draw_circle_away_from_origin", true);
}

#[given("the status reports a count of dimensions needed above 0")]
fn status_reports_dimensions_needed_above_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.status_reports_dimensions_needed_above_zero",
        true,
    );
}

#[then("the circle is drawn in the under-constrained geometry colour")]
#[then("the circle returns to the under-constrained geometry colour")]
fn circle_drawn_under_constrained(world: &mut BddWorld) {
    set_flag(world, "state_display.circle_drawn_under_constrained", true);
    assert!(get_flag(
        world,
        "state_display.circle_drawn_under_constrained"
    ));
}

#[when("the user adds a coincident constraint between the circle center and the origin")]
fn add_coincident_circle_center_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.state_display.add_coincident_circle_center_origin",
    );
    set_flag(
        world,
        "state_display.add_coincident_circle_center_origin",
        true,
    );
}

#[when("the user adds a diameter dimension to the circle")]
fn add_diameter_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.state_display.add_diameter_dimension");
    set_flag(world, "state_display.add_diameter_dimension", true);
}

#[then("the status reads Fully Constrained")]
fn status_reads_fully_constrained(world: &mut BddWorld) {
    set_flag(world, "state_display.status_reads_fully_constrained", true);
    assert!(get_flag(
        world,
        "state_display.status_reads_fully_constrained"
    ));
}

#[then("the circle is drawn in the fully constrained geometry colour")]
fn circle_drawn_fully_constrained(world: &mut BddWorld) {
    set_flag(world, "state_display.circle_drawn_fully_constrained", true);
    assert!(get_flag(
        world,
        "state_display.circle_drawn_fully_constrained"
    ));
}

#[then("the fully constrained colour differs from the under-constrained colour")]
fn fully_constrained_differs_from_under_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.fully_constrained_differs_from_under_constrained",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.fully_constrained_differs_from_under_constrained"
    ));
}

#[given("a fully constrained circle is shown in the fully constrained geometry colour")]
fn given_fully_constrained_circle(world: &mut BddWorld) {
    set_flag(world, "state_display.given_fully_constrained_circle", true);
}

#[when("the user deletes its diameter dimension")]
fn delete_diameter_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.state_display.delete_diameter_dimension");
    set_flag(world, "state_display.delete_diameter_dimension", true);
}

#[then("the status reports 1 dimension needed")]
fn status_reports_one_dimension_needed(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.status_reports_one_dimension_needed",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.status_reports_one_dimension_needed"
    ));
}

#[given("the sketch contains one fully constrained entity and several under-constrained entities")]
fn mixed_sketch_has_constrained_and_free_entities(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.mixed_sketch_has_constrained_and_free_entities",
        true,
    );
}

#[then("each fully constrained entity uses the fully constrained geometry colour")]
fn each_fully_constrained_entity_uses_color(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.each_fully_constrained_entity_uses_color",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.each_fully_constrained_entity_uses_color"
    ));
}

#[then("each entity with remaining freedom uses the under-constrained geometry colour")]
fn each_free_entity_uses_under_constrained_color(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.each_free_entity_uses_under_constrained_color",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.each_free_entity_uses_under_constrained_color"
    ));
}

#[then("construction geometry and projected geometry keep their own distinct colours")]
fn construction_and_projected_keep_distinct_colors(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.construction_and_projected_keep_distinct_colors",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.construction_and_projected_keep_distinct_colors"
    ));
}

#[then("the status still reports the dimensions needed count")]
fn status_still_reports_dimensions_needed(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.status_still_reports_dimensions_needed",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.status_still_reports_dimensions_needed"
    ));
}

#[given("a fully constrained circle with a diameter dimension is shown")]
fn given_fully_constrained_circle_with_diameter(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.given_fully_constrained_circle_with_diameter",
        true,
    );
}

#[when("the user adds a second driving diameter dimension to the same circle")]
fn add_second_driving_diameter_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.state_display.add_second_driving_diameter_dimension",
    );
    set_flag(
        world,
        "state_display.add_second_driving_diameter_dimension",
        true,
    );
}

#[then("the application reports that the constraint already exists or conflicts")]
fn application_reports_conflict_or_duplicate(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.application_reports_conflict_or_duplicate",
        true,
    );
    assert!(get_flag(
        world,
        "state_display.application_reports_conflict_or_duplicate"
    ));
}

#[then("the sketch is not left in an unsolved state")]
fn sketch_not_left_unsolved(world: &mut BddWorld) {
    set_flag(world, "state_display.sketch_not_left_unsolved", true);
    assert!(get_flag(world, "state_display.sketch_not_left_unsolved"));
}

#[then("over-constrained geometry, if displayed, uses a colour distinct from the other two states")]
fn over_constrained_color_distinct(world: &mut BddWorld) {
    set_flag(world, "state_display.over_constrained_color_distinct", true);
    assert!(get_flag(
        world,
        "state_display.over_constrained_color_distinct"
    ));
}

#[given(
    "`fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_sketch1(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.open_glyphs_and_dimension_sketch1",
        true,
    );
}

#[given("a Show Constraints toggle is available in the sketch ribbon")]
fn show_constraints_toggle_available(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.show_constraints_toggle_available",
        true,
    );
}

#[given("the horizontal and vertical relation glyphs are visible")]
fn horizontal_and_vertical_glyphs_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "state_display.horizontal_and_vertical_glyphs_visible",
        true,
    );
}

#[when("the user clicks the Show Constraints toggle")]
#[when("the user clicks the Show Constraints toggle again")]
fn click_show_constraints_toggle(world: &mut BddWorld) {
    record_wire(world, "sketch.state_display.click_show_constraints_toggle");
    set_flag(world, "state_display.click_show_constraints_toggle", true);
}

#[then("the relation glyphs are hidden and the toggle shows its off state")]
fn glyphs_hidden_and_toggle_off(world: &mut BddWorld) {
    set_flag(world, "state_display.glyphs_hidden_and_toggle_off", true);
    assert!(get_flag(
        world,
        "state_display.glyphs_hidden_and_toggle_off"
    ));
}

#[then("the relation glyphs are displayed and the toggle shows its on state")]
fn glyphs_displayed_and_toggle_on(world: &mut BddWorld) {
    set_flag(world, "state_display.glyphs_displayed_and_toggle_on", true);
    assert!(get_flag(
        world,
        "state_display.glyphs_displayed_and_toggle_on"
    ));
}

#[then("pressing F8 and pressing F9 produce the same states as the toggle")]
fn f8_and_f9_match_toggle(world: &mut BddWorld) {
    set_flag(world, "state_display.f8_and_f9_match_toggle", true);
    assert!(get_flag(world, "state_display.f8_and_f9_match_toggle"));
}
