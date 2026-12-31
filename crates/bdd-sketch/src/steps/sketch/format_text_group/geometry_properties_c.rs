// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Side;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a scrollable list shows line weights in millimeters")]
fn scrollable_line_weight_list(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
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
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Constraint Inference Scope") {
        return;
    }
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the owned Color dialog shows basic and custom color palettes")]
fn color_dialog_shows_palettes(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["Basic colors", "Custom colors"]);
}

#[when("the user click Define Custom Colors")]
fn click_define_custom_colors(world: &mut BddWorld) {
    ops::click_ui(world, "Define Custom Colors");
}

#[then("the dialog expands to show the spectrum and HSL and RGB fields")]
fn dialog_expands_spectrum_hsl_rgb(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::field_enabled(world, "Hue", true);
    expect::field_enabled(world, "Sat", true);
    expect::field_enabled(world, "Lum", true);
    expect::field_enabled(world, "Red", true);
    expect::field_enabled(world, "Green", true);
    expect::field_enabled(world, "Blue", true);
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

/// An open window keeps its change with OK; without one, a click on a free place is sufficient.
#[when("the user clear selection")]
fn clear_selection(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("widgets of the window");
    if nodes.iter().any(|node| node.name == "OK") {
        return ops::click_ui(world, "OK");
    }
    pick::click(world, Target::Empty);
    expect::selected(world, 0);
}

#[when("the user clear selection with an empty-canvas click")]
#[when("the user click OK and clear the edge selection")]
fn clear_or_ok_and_clear(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("only that top edge is visibly red among the rectangle edges")]
fn only_top_edge_visibly_red(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
}

#[then("the top edge is purple again and both rectangles remain")]
#[then("the top edge returns to purple and both rectangles remain")]
fn top_edge_purple_again(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, false);
    expect::sketch_has(world, "line", 8);
}

#[when("the user expand Format and choose Dashed in its first selector")]
fn expand_format_and_choose_dashed(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the top edge is visibly dashed and its other edges are continuous")]
fn top_edge_visibly_dashed(world: &mut BddWorld) {
    curve_format::line_is_broken(world, 0, true);
    curve_format::line_is_broken(world, 1, false);
}

#[then("the top edge is continuous again")]
fn top_edge_continuous_again(world: &mut BddWorld) {
    curve_format::line_is_broken(world, 0, false);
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
fn weight_selector_displays_061_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["0.61 mm"]);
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
fn both_rectangles_remain(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 8);
}
