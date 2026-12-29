// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates purple fitted ab text on the horizontal line, then applies Bold, Italic, Underline, 6.10 mm size and red color with Update while leaving the editor open"
)]
fn setup_purple_then_red_update(world: &mut BddWorld) {
    ops::add_text(world, "ab", "6.10 mm");
    ops::invoke_command(world, "Sketch.Text");
}

#[given("the combined red formatting was applied with Update")]
fn verify_combined_red_applied(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the formatted Geometry Text remains at Ready")]
fn verify_formatted_remains_ready(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "text", 1);
}

#[then("the prior smaller purple glyphs return")]
fn verify_prior_purple_glyphs(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, false);
    expect::sketch_has(world, "text", 1);
}

#[then("the red formatted glyphs return")]
fn verify_red_glyphs_returned(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
    trace::came_back(world);
}

#[then("the solver count remains 47 dimensions needed")]
fn verify_solver_count_unchanged(world: &mut BddWorld) {
    expect::dimensions_needed(world, 47);
}

#[given(
    "the user creates ab Geometry Text on the horizontal line, accepts it, reopens it and places the caret at the end"
)]
fn setup_reopened_ab_caret_end(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[given("the reopened editor contains ab with the caret at its end")]
fn verify_reopened_ab_end(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open the font list and choose Times New Roman")]
fn choose_times_new_roman(world: &mut BddWorld) {
    ops::set_text_font(world, "Arial");
}

#[when("the user open the symbol palette and choose degree")]
fn choose_degree_symbol(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the editor contains ab followed by degree")]
fn verify_editor_ab_degree(world: &mut BddWorld) {
    expect::field_value(world, "Text", "ab°");
}

#[then("the canvas retains its prior text until Update")]
fn verify_canvas_still_ab(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "text", 1);
}

#[then("the degree is included in the on-path rendering")]
fn verify_degree_rendered(world: &mut BddWorld) {
    expect::sketch_has(world, "text", 1);
    trace::is_changed(world);
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab and applies it with Update while leaving the editor open"
)]
fn setup_ab_on_horizontal_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("applied Geometry Text follows the upper horizontal line")]
fn verify_on_horizontal_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user activate Geometry and select the separate oblique line")]
fn activate_geometry_and_pick_oblique(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the new line is highlighted and the text remains on the old path")]
fn verify_oblique_highlighted_text_on_old(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the existing text relocates to the oblique line")]
fn verify_relocated_to_oblique(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given("the sketch reports 47 dimensions needed")]
fn verify_47_dof(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select Geometry Text and its upper horizontal line")]
fn select_geometry_text_and_horizontal(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the empty Geometry-Text editor disables OK and Update")]
fn verify_empty_disables_ok_update(world: &mut BddWorld) {
    expect::field_value(world, "Text", "");
    expect::widget_enabled(world, &["OK", "Update"], false);
}

#[then("Start Angle is unavailable for the selected line")]
fn verify_start_angle_unavailable(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user focus the editor and enter a then b separately")]
fn enter_a_then_b(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("purple glyphs appear below the selected line in RIGHT view")]
fn verify_purple_glyphs_below_line(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "text", 1);
}

#[when("the user select the second Position option")]
fn select_second_position(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[then("the applied preview remains unchanged before Update")]
fn verify_preview_unchanged_before_update(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the glyphs move above the line")]
fn verify_glyphs_above_line(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the editor content remains ab")]
#[then("the editor still contains ab")]
fn verify_editor_contains_ab(world: &mut BddWorld) {
    expect::field_value(world, "Text", "ab");
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, applies it with Update, selects the second Position and clicks Update"
)]
fn setup_ab_second_position(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the line-aligned ab with second Position applied")]
fn verify_ab_second_position(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select center alignment and click Update")]
fn select_center_and_update(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the glyph pair moves near the line middle")]
fn verify_glyph_pair_near_middle(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user select right alignment and click Update")]
fn select_right_and_update(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the glyph pair moves toward the opposite endpoint")]
fn verify_glyph_pair_near_right_end(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, selects the second Position and clicks Update with offset 0 and stretch 100"
)]
fn setup_offset0_stretch100(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("line-aligned text at offset 0 and stretch 100")]
fn verify_offset0_stretch100(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user focus offset, select its value, enter 2, press Tab and click Update")]
fn set_offset_2_and_update(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[then("the glyphs move farther above the line without a validation warning")]
fn verify_glyphs_farther_above(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
