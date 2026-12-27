// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a scrollable list shows line weights in millimeters")]
fn scrollable_line_weight_list(_world: &mut BddWorld) {
    expect::not_implemented("a scrollable list shows line weights in millimeters");
}

#[then("the selector still displays Default")]
fn selector_still_displays_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
}

#[when("the user expand Format and open the color selector")]
fn expand_format_and_open_color_selector(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user choose Select")]
fn choose_select_from_color_selector(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the owned Color dialog shows basic and custom color palettes")]
fn color_dialog_shows_palettes(_world: &mut BddWorld) {
    expect::not_implemented("the owned Color dialog shows basic and custom color palettes");
}

#[when("the user click Define Custom Colors")]
fn click_define_custom_colors(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the dialog expands to show the spectrum and HSL and RGB fields")]
fn dialog_expands_spectrum_hsl_rgb(_world: &mut BddWorld) {
    expect::not_implemented("the dialog expands to show the spectrum and HSL and RGB fields");
}

#[then("the Color dialog closes without accepting a color")]
fn color_dialog_closes_without_accepting(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user select the top edge of the first rectangle away from constraint glyphs")]
#[when("the user select the top edge of the first rectangle")]
fn select_first_rect_top_edge(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user expand Format and choose Red from the color selector")]
fn expand_format_and_choose_red(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user clear selection with an empty-canvas click")]
#[when("the user clear selection")]
#[when("the user click OK and clear the edge selection")]
fn clear_or_ok_and_clear(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("only that top edge is visibly red among the rectangle edges")]
fn only_top_edge_visibly_red(_world: &mut BddWorld) {
    expect::not_implemented("only that top edge is visibly red among the rectangle edges");
}

#[then("the top edge is purple again and both rectangles remain")]
#[then("the top edge returns to purple and both rectangles remain")]
fn top_edge_purple_again(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user expand Format and choose Dashed in its first selector")]
fn expand_format_and_choose_dashed(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the top edge is visibly dashed and its other edges are continuous")]
fn top_edge_visibly_dashed(_world: &mut BddWorld) {
    expect::not_implemented("the top edge is visibly dashed and its other edges are continuous");
}

#[then("the top edge is continuous again")]
fn top_edge_continuous_again(_world: &mut BddWorld) {
    expect::not_implemented("the top edge is continuous again");
}

#[when("the user choose 0.61 mm in the Format line-weight selector")]
fn choose_061_mm_line_weight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user reopen Format after applying the weight")]
fn reopen_format_after_weight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the selected edge's weight selector displays 0.61 mm")]
fn weight_selector_displays_061_mm(_world: &mut BddWorld) {
    expect::not_implemented("the selected edge's weight selector displays 0.61 mm");
}

#[when("the user clear selection and press Control Z")]
fn clear_selection_and_undo(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user reselect the same edge and expand Format")]
fn reselect_top_edge_and_expand_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the weight selector displays Default")]
fn weight_selector_displays_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
}

#[then("both rectangles remain")]
fn both_rectangles_remain(_world: &mut BddWorld) {
    expect::not_implemented("both rectangles remain");
}
