// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 4) (#4306).

use super::circular_preview::{self, Look};
use super::circular_tool::{SIX_ON_FULL, Seed};
use super::{circular_tool, ops};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::transforms_group::rotate_tool::set_option;
use crate::steps::sketch::{assertions, panel_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin in this session"
)]
fn create_default_assoc_pattern(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Circle, SIX_ON_FULL);
}

#[given("an associative circular pattern has been created")]
#[given("the user have exited the pattern editor")]
fn verify_pattern_created_and_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], false);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[then("the created pattern disappears")]
fn created_pattern_disappears(world: &mut BddWorld) {
    trace::went_away(world);
    panel_checks::browser_has(world, "Circular Pattern", false);
}

#[then("the visible distribution and pattern browser entry return")]
fn distribution_and_browser_entry_return(world: &mut BddWorld) {
    trace::came_back(world);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the user retain count 6 and angle 360 degrees")]
fn retain_count_6_angle_360(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 6.0);
    panel_checks::number_is(world, "Angle", 360.0);
}

#[when("the user retain Associative and Fitted checked and accept")]
fn retain_assoc_fitted_and_accept(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative", "Fitted"], true);
    circular_tool::accept(world);
}

#[then("five additional circles and distribution annotations appear")]
fn five_additional_circles_appear(world: &mut BddWorld) {
    trace::has_new(world, "circle", 5);
}

#[when("the user undo and immediately redo")]
fn undo_and_immediately_redo(world: &mut BddWorld) {
    ops::undo(world);
    trace::went_away(world);
    ops::redo(world);
}

#[then("the visible circular-array copies and annotations disappear and return")]
fn copies_disappear_and_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[when("the user set count 4 and angle 180 degrees with Associative and Fitted checked")]
fn set_4_180_assoc_fitted(world: &mut BddWorld) {
    circular_tool::set_spread(world, circular_tool::FOUR_ON_HALF);
    for option in ["Associative", "Fitted"] {
        set_option(world, option, true);
    }
}

#[then("four distinct circle positions span the half-turn about the selected center")]
fn four_distinct_positions(world: &mut BddWorld) {
    trace::is_unchanged(world);
    circular_preview::looks(world, [0.0; 2], &[0.0, 60.0, 120.0, 180.0], Look::Copy);
}

#[when("the user disable Fitted")]
fn disable_fitted(world: &mut BddWorld) {
    set_option(world, "Fitted", false);
}

#[then("only two circle positions are visually distinguishable")]
fn only_two_circle_positions(world: &mut BddWorld) {
    circular_preview::looks(world, [0.0; 2], &[0.0, 180.0], Look::Copy);
    circular_preview::looks(world, [0.0; 2], &[60.0, 120.0], Look::Nothing);
}

#[when("the user reenable Fitted and reverse direction")]
fn reenable_fitted_and_reverse(world: &mut BddWorld) {
    set_option(world, "Fitted", true);
    set_option(world, "Reverse", true);
}

#[then("four distinct positions span the opposite half-turn")]
fn four_distinct_opposite_positions(world: &mut BddWorld) {
    circular_preview::looks(world, [0.0; 2], &[0.0, -60.0, -120.0, -180.0], Look::Copy);
    circular_preview::looks(world, [0.0; 2], &[60.0, 120.0], Look::Nothing);
}

#[when("the user accept")]
fn user_accept(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Constraint Inference Scope") {
        ops::click_ui(world, "Close");
        return;
    }
    circular_tool::accept(world);
}

#[then(
    "three additional circles, the half-turn annotation, and a browser pattern entry are created"
)]
fn three_circles_annotation_and_browser(world: &mut BddWorld) {
    trace::has_new(world, "circle", 3);
    annotation::shown(world, &["180"]);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[then("the added circle representations retain construction-style outlines")]
fn added_circles_retain_construction(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let circles: Vec<_> = rows.iter().filter(|row| row.kind == "circle").collect();
    assert!(
        !circles.is_empty() && circles.iter().all(|row| row.construction),
        "circles: expected only construction geometry, got {circles:?}"
    );
}

#[given(
    "the user opens Circular Pattern and selects the independent horizontal line and sketch origin"
)]
fn open_select_line_and_origin(world: &mut BddWorld) {
    circular_tool::open_about_origin(world, Seed::Line);
}

#[given("the independent horizontal line is selected as Geometry")]
#[given("the origin is selected as Axis")]
fn verify_line_and_origin(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the options show count6 and angle360 degrees")]
fn options_show_6_360(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 6.0);
    panel_checks::number_is(world, "Angle", 360.0);
}

#[when("Fitted is cleared and OK is clicked")]
fn clear_fitted_and_ok(world: &mut BddWorld) {
    set_option(world, "Fitted", false);
    circular_tool::accept(world);
}

#[then("a circular pattern browser entry is created")]
fn circular_pattern_entry_created(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[then("only the seed-side line position is visually distinguishable")]
fn only_seed_side_line_distinguishable(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
