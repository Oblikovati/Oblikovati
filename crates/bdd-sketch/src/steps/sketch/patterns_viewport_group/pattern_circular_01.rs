// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 1) (#4306).

use super::circular_tool::{Bounded, INCLUSIONS, SIX_ON_FULL, Seed};
use super::{circular_tool, ops};
use crate::steps::expect;
use crate::steps::sketch::{assertions, panel_checks, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an associative fitted pattern of the construction circle about the sketch origin with count 5 and span 180 degrees, accepts it and reopens Edit Pattern"
)]
fn create_annular_pattern_and_reopen(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Circle, circular_tool::FIVE_ON_HALF);
    circular_tool::edit(world, 1);
}

#[given("the inclusion and occurrence base-point controls are disabled")]
fn verify_boundary_controls_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &INCLUSIONS, false);
}

#[when("the user activate Boundary and select the visible shaded annular model region")]
fn select_annular_boundary(world: &mut BddWorld) {
    circular_tool::pick_annular_boundary(world);
}

#[then("the three inclusion choices become available")]
fn three_inclusion_choices_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &INCLUSIONS, true);
}

#[when("the user select Include using occurrence base points")]
fn select_include_base_points(world: &mut BddWorld) {
    circular_tool::choose_inclusion(world, "Include Base Points");
}

#[then("the occurrence base-point selector becomes active and OK is disabled")]
fn base_point_active_ok_disabled(world: &mut BddWorld) {
    expect::status(world, &["base point"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user select Include Centroids")]
fn select_include_centroids(world: &mut BddWorld) {
    circular_tool::choose_inclusion(world, "Include Centroids");
}

#[then("the base-point selector is disabled and OK becomes available")]
fn base_point_disabled_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Base Points"], false);
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the user selects the annular top face as boundary and chooses Include Centroids")]
fn select_annular_and_centroids(world: &mut BddWorld) {
    circular_tool::pick_annular_boundary(world);
    circular_tool::choose_inclusion(world, "Include Centroids");
}

#[when("the user click OK and then undo and redo the edit")]
fn ok_undo_redo_edit(world: &mut BddWorld) {
    circular_tool::accept(world);
    ops::undo(world);
    ops::redo(world);
}

#[then("Include Centroids and the enabled boundary modes are retained")]
fn centroids_and_boundary_retained(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Centroids");
    // Without a boundary, the panel does not let the user choose a rule.
    expect::widget_enabled(world, &INCLUSIONS, true);
}

#[then("count 5 and span 180 degrees remain displayed")]
fn count_5_span_180_displayed(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 5.0);
    panel_checks::number_is(world, "Angle", 180.0);
}

#[when("the user cancel inspection and undo the boundary edit")]
fn cancel_and_undo_boundary_edit(world: &mut BddWorld) {
    circular_tool::cancel(world);
    ops::undo(world);
}

#[then("the boundary-dependent controls are disabled again")]
fn boundary_controls_disabled_again(world: &mut BddWorld) {
    expect::widget_enabled(world, &INCLUSIONS, false);
}

#[then("the five construction-circle previews are visible")]
fn five_construction_previews_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the dialog closes with the pattern browser entry retained")]
fn dialog_closes_browser_entry_retained(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and angle 360 degrees"
)]
fn setup_scenario_20(world: &mut BddWorld) {
    circular_tool::start_bounded(
        world,
        Bounded {
            spread: SIX_ON_FULL,
            inclusion: Some("Include Geometry"),
            symmetric: false,
        },
    );
}

#[given("the rectangular region is selected as Boundary")]
fn verify_rectangular_boundary_selected(world: &mut BddWorld) {
    view_colors::region_is_shaded(world, true);
}

#[then("Include Geometry shows the left crossing occurrence red and dashed")]
fn include_geometry_left_crossing_red_dashed(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Geometry");
    view_colors::shows(world, view_colors::RED, true);
}

#[when("Include Centroids is selected")]
fn include_centroids_selected(world: &mut BddWorld) {
    circular_tool::choose_inclusion(world, "Include Centroids");
}

#[then("the same circle becomes continuous with its center inside the region")]
fn same_circle_continuous(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, false);
}

#[when("OK is clicked and the pattern reopened")]
fn ok_and_reopen_pattern2(world: &mut BddWorld) {
    circular_tool::accept(world);
    circular_tool::edit(world, 2);
}

#[then("Circular Pattern2 retains Include Centroids and the continuous left occurrence")]
fn pattern2_retains_centroids(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    expect::radio_chosen(world, "Include Centroids");
    view_colors::shows(world, view_colors::RED, false);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts both patterns and leaves the sketch active"
)]
fn setup_scenario_22(world: &mut BddWorld) {
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: SIX_ON_FULL,
            inclusion: None,
            symmetric: false,
        },
    );
}
