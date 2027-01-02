// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::format_picture;
use super::format_picture::{OTHER_EDGES, TOP_EDGE};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::view_colors::{PURPLE, RED};
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("a scrollable list shows line weights in millimeters")]
fn scrollable_line_weight_list(world: &mut BddWorld) {
    format_tool::offers(world, &["0.05 mm", "3.99 mm", "Default"]);
}

#[then("the selector still displays Default")]
fn selector_still_displays_default(world: &mut BddWorld) {
    format_tool::list_is_open(world, false);
    format_tool::shows(world, ["Default"; 3]);
}

#[when("the user expand Format and open the color selector")]
fn expand_format_and_open_color_selector(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::COLOR);
}

#[when("the user choose Select")]
fn choose_select_from_color_selector(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("widgets of the window");
    if nodes.iter().any(|n| n.name == "Constraint Inference Scope") {
        return;
    }
    format_tool::choose_row(world, "Select");
}

#[then("the owned Color dialog shows basic and custom color palettes")]
fn color_dialog_shows_palettes(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["Basic colors", "Custom colors"]);
}

#[when("the user click Define Custom Colors")]
fn click_define_custom_colors(world: &mut BddWorld) {
    format_tool::define_colors(world);
}

#[then("the dialog expands to show the spectrum and HSL and RGB fields")]
fn dialog_expands_spectrum_hsl_rgb(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["Color Field", "Brightness"]);
    for field in ["Hue", "Saturation", "Luminance", "Red", "Green", "Blue"] {
        expect::field_enabled(world, field, true);
    }
}

#[then("the Color dialog closes without accepting a color")]
fn color_dialog_closes_without_accepting(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], false);
    expect::field_value(world, format_tool::COLOR, "Default");
}

#[when("the user select the top edge of the first rectangle away from constraint glyphs")]
#[when("the user select the top edge of the first rectangle")]
fn select_first_rect_top_edge(world: &mut BddWorld) {
    format_picture::select(world, TOP_EDGE);
}

#[when("the user expand Format and choose Red from the color selector")]
fn expand_format_and_choose_red(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::COLOR, "Red");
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
fn clear_with_empty_click(world: &mut BddWorld) {
    format_tool::clear(world);
}

#[when("the user click OK and clear the edge selection")]
fn accept_and_clear(world: &mut BddWorld) {
    format_tool::click_front(world, "OK");
    expect::panel_open(world, &["Color"], false);
    format_tool::clear(world);
}

#[then("only that top edge is visibly red among the rectangle edges")]
fn only_top_edge_visibly_red(world: &mut BddWorld) {
    format_picture::has_color(world, TOP_EDGE, RED);
    for edge in OTHER_EDGES {
        format_picture::has_color(world, edge, PURPLE);
    }
}

#[then("the top edge is purple again and both rectangles remain")]
#[then("the top edge returns to purple and both rectangles remain")]
fn top_edge_purple_again(world: &mut BddWorld) {
    format_tool::clear(world);
    format_picture::has_color(world, TOP_EDGE, PURPLE);
    expect::sketch_has(world, "line", ALL_LINES);
}

#[when("the user expand Format and choose Dashed in its first selector")]
fn expand_format_and_choose_dashed(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
}

#[then("the top edge is visibly dashed and its other edges are continuous")]
fn top_edge_visibly_dashed(world: &mut BddWorld) {
    format_picture::is_broken(world, TOP_EDGE, true);
    for edge in OTHER_EDGES {
        format_picture::is_broken(world, edge, false);
    }
}

#[then("the top edge is continuous again")]
fn top_edge_continuous_again(world: &mut BddWorld) {
    format_picture::is_broken(world, TOP_EDGE, false);
}

#[when("the user choose 0.61 mm in the Format line-weight selector")]
fn choose_061_mm_line_weight(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::WEIGHT, "0.61 mm");
}

#[when("the user reopen Format after applying the weight")]
fn reopen_format_after_weight(world: &mut BddWorld) {
    format_tool::reopen(world);
}

#[then("the selected edge's weight selector displays 0.61 mm")]
fn weight_selector_displays_061_mm(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::field_value(world, format_tool::WEIGHT, "0.61 mm");
}

#[when("the user clear selection and press Control Z")]
fn clear_selection_and_undo(world: &mut BddWorld) {
    format_tool::clear(world);
    ops::undo(world);
}

#[when("the user reselect the same edge and expand Format")]
fn reselect_top_edge_and_expand_format(world: &mut BddWorld) {
    format_picture::select(world, TOP_EDGE);
}

#[then("the weight selector displays Default")]
fn weight_selector_displays_default(world: &mut BddWorld) {
    expect::field_value(world, format_tool::WEIGHT, "Default");
}

#[then("both rectangles remain")]
fn both_rectangles_remain(world: &mut BddWorld) {
    expect::sketch_has(world, "line", ALL_LINES);
}

/// Each line of `start.opd`: two rectangles and two segments.
const ALL_LINES: usize = 10;
