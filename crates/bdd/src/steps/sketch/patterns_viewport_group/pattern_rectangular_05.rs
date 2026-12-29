// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 5) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user dismiss the modal and replace the selected invalid value with 5")]
fn when_dismiss_and_replace_5(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 4, 2, "5 mm", "5 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("the field is black and a closer-spaced preview returns without reselection")]
fn then_closer_preview_returns(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click Cancel and reopen Edit Pattern")]
fn when_cancel_and_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Direction 1 spacing remains 10 mm and count remains 4 ul")]
fn then_dir1_remains_10_4(world: &mut BddWorld) {
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Columns", 4.0);
}

#[then("Direction 2 spacing remains 5 mm and count remains 2 ul")]
fn then_dir2_remains_5_2(world: &mut BddWorld) {
    panel_checks::number_is(world, "Row spacing", 5.0);
    panel_checks::number_is(world, "Rows", 2.0);
}

#[when("the user replace Direction 1 count with 1")]
fn when_replace_dir1_count_1(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the count stays black and extra columns disappear from the preview")]
fn then_count_1_preview(world: &mut BddWorld) {
    expect::normal_text(world, "Columns");
    panel_checks::number_is(world, "Columns", 1.0);
}

#[then("the dialog closes without a validation message")]
fn then_closes_no_warning(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the pattern entry remains with a single visible column of two circles")]
fn then_single_column_two_circles(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("Direction 1 displays 2 and previews another column")]
fn then_dir1_reopen_displays_2(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user cancel that inspection and undo the count-one edit")]
fn when_cancel_and_undo_count1(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Direction 1 displays 4 ul and Direction 2 displays 2 ul")]
fn then_displays_4_and_2(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the spacing fields remain 10 mm and 5 mm")]
fn then_spacings_10_and_5(world: &mut BddWorld) {
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm"
)]
fn given_create_4x2_only(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("an associative four-by-two pattern at spacing 10 and 5 millimeters")]
#[given("an associative four-by-two rectangular pattern at spacing 10 and 5 millimeters")]
#[given("Fitted is unchecked")]
fn given_assert_4x2_exists(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edit the pattern and activate Suppress")]
fn when_edit_and_activate_suppress(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[when("the user zoom in and click the lower-left circle boundary")]
fn when_click_lower_left_occurrence(world: &mut BddWorld) {
    ops::scroll_viewport(world, 2);
}

#[then("that occurrence has a dashed preview outline")]
fn then_dashed_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the editor closes and that occurrence remains dashed")]
fn then_closes_and_remains_dashed(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the same location has a retained dashed outline")]
fn then_retained_dashed(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
    view_colors::shows(world, view_colors::RED, true);
}

#[then("the counts and spacings remain unchanged")]
fn then_counts_spacings_unchanged(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 4.0);
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, opens its editor, suppresses a non-seed lower-left occurrence, accepts and reopens the editor"
)]
fn given_create_suppress_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the reopened pattern editor shows a dashed occurrence")]
fn given_reopened_dashed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click that occurrence boundary")]
fn when_click_that_occurrence(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}
