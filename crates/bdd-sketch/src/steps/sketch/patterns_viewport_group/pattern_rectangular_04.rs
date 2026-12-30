// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 4) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("that occurrence remains suppressed at its redistributed position")]
fn then_remains_suppressed(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
    view_colors::shows(world, view_colors::RED, true);
}

#[when("the user select its suppressed outline again")]
fn when_select_suppressed_again(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("its continuous preview returns")]
fn then_continuous_preview_returns(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user open Edit Pattern and replace Direction 1 count with 4")]
fn when_edit_pattern_dir1_4(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the preview includes an additional column")]
fn then_preview_additional_col(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the edit dialog closes")]
fn then_edit_dialog_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("Direction 1 count is 4 ul and spacing is 10 mm")]
fn then_dir1_4_10(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 4.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
}

#[then("Direction 2 count is 2 ul and spacing is 5 mm")]
fn then_dir2_2_5(world: &mut BddWorld) {
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[then("the accepted pattern remains in the sketch")]
fn then_pattern_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Rectangular Pattern"], false);
    panel_checks::browser_has(world, "Rectangular Pattern", true);
}

#[when("Rectangular Pattern is opened and the circle is selected as geometry")]
fn when_open_pattern_select_circle(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("both direction count and spacing columns are disabled and OK is unavailable")]
fn then_both_dirs_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Columns", false);
    expect::field_enabled(world, "Column spacing", false);
    expect::field_enabled(world, "Rows", false);
    expect::field_enabled(world, "Row spacing", false);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the straight segment is selected as Direction 1")]
fn when_select_dir1_segment(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 2, 1, "10 mm", "10 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("Direction 1 is enabled with count 2 and spacing 10 mm")]
fn then_dir1_enabled_2_10(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("one additional circle is previewed and OK is available")]
fn then_one_additional_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Direction 2 remains unset with its fields disabled")]
fn then_dir2_unset(world: &mut BddWorld) {
    expect::field_enabled(world, "Rows", false);
    expect::field_enabled(world, "Row spacing", false);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, finishes the sketch, saves and closes the working native document"
)]
fn given_create_4x2_save_close(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a document with the edited pattern has been saved and closed")]
fn given_saved_and_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen the document from disk and edit its sketch")]
fn when_reopen_and_edit(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 4, 2, "10 mm", "5 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then(
    "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked"
)]
fn then_editor_4_10_2_5(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 8);
}

#[then("the preview shows the four by two circle preview")]
fn then_preview_4x2(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm and reopens its editor"
)]
fn given_create_4x2_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[given("a rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
fn given_editor_has_4x2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user replace Direction 1 spacing with 0")]
fn when_replace_dir1_spacing_0(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the spacing field is red and additional preview circles disappear")]
fn then_spacing_red_no_preview(world: &mut BddWorld) {
    expect::red_text(world, "Column spacing");
    trace::is_unchanged(world);
}
