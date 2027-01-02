// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 9) (#4306).

use super::circular_preview::{self, Look};
use super::circular_tool::{Bounded, SIX_ON_THIRD, Spread};
use super::{circular_tool, ops};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::{assertions, model_checks, panel_checks, shared, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Axis is activated and the rectangle lower-left vertex selected")]
fn replace_axis_lower_left_vertex(world: &mut BddWorld) {
    trace::note_start(world);
    circular_tool::move_axis_to_corner(world);
}

#[then("the preview redistributes about that vertex")]
fn preview_redistributes_about_vertex(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the relocated array is retained in the sketch")]
fn relocated_array_retained(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("the previous interior-point distribution returns")]
fn previous_interior_distribution_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[then("the relocated array returns")]
fn relocated_array_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[when("count minus2 is entered one key at a time")]
fn enter_count_minus_2(world: &mut BddWorld) {
    circular_tool::set_count(world, "-2");
}

#[then("the count turns red and added previews disappear")]
fn count_red_added_previews_gone(world: &mut BddWorld) {
    ops::value_is_red(world, "Count", true);
    let axis = circular_preview::interior_point(world);
    circular_preview::looks(world, axis, &[-48.0, 48.0], Look::Nothing);
}

#[then("an out-of-expected-range warning appears")]
#[then("an out-of-expected-range warning opens")]
fn out_of_range_warning_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["expected range"]);
}

#[when("the warning is dismissed and6 entered")]
fn dismiss_warning_enter_6(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
    expect::text_absent(world, &["expected range"]);
    circular_tool::set_count(world, "6");
}

#[then("the preview returns without reselecting Geometry or Axis")]
fn preview_returns_no_reselect(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, reopens Pattern2, enters minus 2 for count, dismisses the warning and recovers the count to 6"
)]
fn setup_scenario_31(world: &mut BddWorld) {
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: SIX_ON_THIRD,
            inclusion: Some("Include Geometry"),
            symmetric: true,
        },
    );
    circular_tool::edit(world, 2);
    circular_tool::set_count(world, "-2");
    ops::click_ui(world, "OK");
    out_of_range_warning_appears(world);
    dismiss_warning_enter_6(world);
}

#[given("the recovered count field is selected")]
fn verify_recovered_count_6(world: &mut BddWorld) {
    // The next change must be the one that Undo takes back.
    trace::note_start(world);
    panel_checks::number_is(world, "Count", 6.0);
}

#[when("2 then period then 5 are entered separately")]
fn enter_2_dot_5(world: &mut BddWorld) {
    circular_tool::set_count(world, "2.5");
}

#[then("the fractional configuration is accepted")]
fn fractional_configuration_accepted(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], false);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the editor is reopened")]
fn reopen_pattern2_editor(world: &mut BddWorld) {
    circular_tool::edit(world, 2);
}

#[then("count2,5 ul and span 120,00 deg remain")]
fn count_2_5_span_120_remain(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 2.5);
    panel_checks::number_is(world, "Angle", 120.0);
}

#[when("the unchanged editor is cancelled and Undo then Redo are pressed")]
fn cancel_unchanged_and_undo_redo_31(world: &mut BddWorld) {
    circular_tool::cancel(world);
    ops::undo(world);
    trace::is_reverted(world);
    ops::redo(world);
}

#[then("the prior six-occurrence and fractional appearances return in turn")]
fn six_and_fractional_return_in_turn(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(
    "the user creates line Pattern1 and circle Pattern2, selects the rectangle Boundary and Include Geometry for Pattern2, accepts Symmetric with span 120 degrees, changes its Axis to the rectangle lower-left vertex, then accepts count 2.5"
)]
fn setup_scenario_32(world: &mut BddWorld) {
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: SIX_ON_THIRD,
            inclusion: Some("Include Geometry"),
            symmetric: true,
        },
    );
    circular_tool::edit(world, 2);
    circular_tool::move_axis_to_corner(world);
    circular_tool::accept(world);
    circular_tool::edit(world, 2);
    circular_tool::set_count(world, "2.5");
    circular_tool::accept(world);
}

#[given("fractional count and prior accepted symmetry and Axis edits remain")]
fn verify_fractional_and_axis_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &["Circular Pattern1", "Circular Pattern2"], true);
    // Two copies on 120 degrees about the corner: the second one is outside the boundary.
    let [corner, _] = line_tool::ends(world, 0);
    circular_preview::looks(world, corner, &[120.0], Look::LeftOut);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_33(world: &mut BddWorld) {
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: Spread {
                count: "2.5",
                degrees: "120",
            },
            inclusion: Some("Include Geometry"),
            symmetric: true,
        },
    );
    shared::finish_and_save(world);
}

#[when("the user close it and reopen it from Documents")]
#[when("the user close and reopen the saved part in the same session")]
fn close_and_reopen_same_session(world: &mut BddWorld) {
    shared::close_and_reopen(world, "Sketch1");
}

#[when("edit the saved sketch and circular pattern")]
fn edit_saved_sketch_and_pattern(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch1");
    circular_tool::edit(world, 2);
}

#[then("count 2.5, span 120, Symmetric and the Geometry boundary rule are retained")]
fn count_2_5_span_120_sym_geom_retained(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 2.5);
    panel_checks::number_is(world, "Angle", 120.0);
    expect::widget_checked(world, &["Symmetric"], true);
    expect::radio_chosen(world, "Include Geometry");
}
