// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-state-display` (state_display) Cucumber steps (#4306).

use super::{common, state_circle};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::view_colors::{self, Color};
use crate::steps::sketch::{relation_checks, shared_asserts, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const EMPTY_SKETCH: &str = "fixtures/cad/planar-sketch-empty-xy.opd";
const SHOW_CONSTRAINTS: &str = "Show Constraints";
const MARKS: [&str; 2] = ["Horizontal constraint", "Vertical constraint"];

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 active")]
fn open_empty_xy_sketch1(world: &mut BddWorld) {
    common::open_sketch_fixture(world, EMPTY_SKETCH);
}

#[given("the user draws a circle away from the origin")]
fn draw_circle_away_from_origin(world: &mut BddWorld) {
    state_circle::draw(world);
}

#[given("the status reports a count of dimensions needed above 0")]
fn status_reports_dimensions_needed_above_zero(world: &mut BddWorld) {
    // A free circle has a center with two coordinates, and a radius.
    expect::dimensions_needed(world, 3);
    expect::text_shown(world, &["3 dimensions needed"]);
}

#[then("the circle is drawn in the under-constrained geometry colour")]
fn circle_drawn_under_constrained(world: &mut BddWorld) {
    state_circle::note_free_color(world);
}

#[then("the circle returns to the under-constrained geometry colour")]
fn circle_returns_to_under_constrained(world: &mut BddWorld) {
    state_circle::has_free_color(world, true);
}

#[when("the user adds a coincident constraint between the circle center and the origin")]
fn add_coincident_circle_center_origin(world: &mut BddWorld) {
    state_circle::join_to_origin(world);
}

#[when("the user adds a diameter dimension to the circle")]
fn add_diameter_dimension(world: &mut BddWorld) {
    state_circle::add_diameter(world);
}

#[then("the status reads Fully Constrained")]
fn status_reads_fully_constrained(world: &mut BddWorld) {
    state_circle::is_fully_constrained(world);
}

#[then("the circle is drawn in the fully constrained geometry colour")]
#[then("the fully constrained colour differs from the under-constrained colour")]
fn circle_drawn_fully_constrained(world: &mut BddWorld) {
    state_circle::has_free_color(world, false);
}

#[given("a fully constrained circle is shown in the fully constrained geometry colour")]
#[given("a fully constrained circle with a diameter dimension is shown")]
fn given_fully_constrained_circle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, EMPTY_SKETCH);
    state_circle::draw(world);
    state_circle::note_free_color(world);
    state_circle::join_to_origin(world);
    state_circle::add_diameter(world);
    state_circle::is_fully_constrained(world);
    state_circle::has_free_color(world, false);
}

#[when("the user deletes its diameter dimension")]
fn delete_diameter_dimension(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "20", "Delete");
}

#[then("the status reports 1 dimension needed")]
fn status_reports_one_dimension_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 1);
    expect::text_shown(world, &["1 dimension needed"]);
}

#[given("the sketch contains one fully constrained entity and several under-constrained entities")]
fn mixed_sketch_has_constrained_and_free_entities(world: &mut BddWorld) {
    let [fixed, free] = state_circle::line_colors(world);
    assert!(
        !fixed.is_empty() && free.len() > 1,
        "lines: expected a fixed one and some free ones, got {fixed:?} and {free:?}"
    );
}

#[then("each fully constrained entity uses the fully constrained geometry colour")]
fn each_fully_constrained_entity_uses_color(world: &mut BddWorld) {
    let [fixed, free] = state_circle::line_colors(world);
    let is_new = |color: &Color| {
        free.iter()
            .all(|other| !view_colors::is_near(*color, *other))
    };
    let is_one = fixed
        .iter()
        .all(|color| view_colors::is_near(*color, fixed[0]));
    assert!(
        is_one && fixed.iter().all(is_new),
        "fixed lines: expected one color of their own, got {fixed:?}, and {free:?} for the free ones"
    );
}

#[then("each entity with remaining freedom uses the under-constrained geometry colour")]
fn each_free_entity_uses_under_constrained_color(world: &mut BddWorld) {
    let [_, free] = state_circle::line_colors(world);
    let is_one = free
        .iter()
        .all(|color| view_colors::is_near(*color, free[0]));
    assert!(is_one, "free lines: expected one color, got {free:?}");
}

#[then("construction geometry and projected geometry keep their own distinct colours")]
fn construction_and_projected_keep_distinct_colors(world: &mut BddWorld) {
    relation_checks::has_construction_and_reference(world);
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[then("the status still reports the dimensions needed count")]
fn status_still_reports_dimensions_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
    expect::text_shown(world, &["13 dimensions needed"]);
}

#[when("the user adds a second driving diameter dimension to the same circle")]
fn add_second_driving_diameter_dimension(world: &mut BddWorld) {
    trace::note_start(world);
    round_tool::place_size(world, Target::CirclePerimeter, "Diameter");
}

#[then("the application reports that the constraint already exists or conflicts")]
fn application_reports_conflict_or_duplicate(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Diameter Dimension");
    common::click_ui(world, "Cancel");
    round_tool::leave(world);
}

#[then("the sketch is not left in an unsolved state")]
fn sketch_not_left_unsolved(world: &mut BddWorld) {
    trace::is_unchanged(world);
    shared_asserts::assert_sketch_healthy(world);
}

#[then("over-constrained geometry, if displayed, uses a colour distinct from the other two states")]
fn over_constrained_color_distinct(world: &mut BddWorld) {
    // The refused dimension must leave no geometry that needs the color of a conflict.
    state_circle::is_fully_constrained(world);
    state_circle::has_free_color(world, false);
}

#[given(
    "`fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_sketch1(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/glyphs-and-dimension.opd",
    );
    pick::look_at_sketch(world);
}

/// Open the Constrain panel if it is folded: a command in a folded panel closes it.
fn show_toggle(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    if !nodes.iter().any(|node| node.name == SHOW_CONSTRAINTS) {
        common::click_ui(world, "Constrain");
    }
}

#[given("a Show Constraints toggle is available in the sketch ribbon")]
fn show_constraints_toggle_available(world: &mut BddWorld) {
    show_toggle(world);
    expect::widget_enabled(world, &[SHOW_CONSTRAINTS], true);
}

#[given("the horizontal and vertical relation glyphs are visible")]
fn horizontal_and_vertical_glyphs_visible(world: &mut BddWorld) {
    common::tap_key_step(world, "F8");
    marks_and_toggle_are(world, true);
}

#[when("the user clicks the Show Constraints toggle")]
#[when("the user clicks the Show Constraints toggle again")]
fn click_show_constraints_toggle(world: &mut BddWorld) {
    show_toggle(world);
    common::click_ui(world, SHOW_CONSTRAINTS);
}

fn marks_and_toggle_are(world: &mut BddWorld, shown: bool) {
    if shown {
        expect::text_shown(world, &MARKS);
    } else {
        expect::text_absent(world, &MARKS);
    }
    show_toggle(world);
    expect::widget_checked(world, &[SHOW_CONSTRAINTS], shown);
}

#[then("the relation glyphs are hidden and the toggle shows its off state")]
fn glyphs_hidden_and_toggle_off(world: &mut BddWorld) {
    marks_and_toggle_are(world, false);
}

#[then("the relation glyphs are displayed and the toggle shows its on state")]
fn glyphs_displayed_and_toggle_on(world: &mut BddWorld) {
    marks_and_toggle_are(world, true);
}

#[then("pressing F8 and pressing F9 produce the same states as the toggle")]
fn f8_and_f9_match_toggle(world: &mut BddWorld) {
    for (key, shown) in [("F9", false), ("F8", true)] {
        common::tap_key_step(world, key);
        marks_and_toggle_are(world, shown);
    }
}
