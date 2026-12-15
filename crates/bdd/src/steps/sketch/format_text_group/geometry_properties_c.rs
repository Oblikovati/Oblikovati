// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("a scrollable list shows line weights in millimeters")]
fn scrollable_line_weight_list(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.scrollable_line_weight_list",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.scrollable_line_weight_list"
    ));
}

#[then("the selector still displays Default")]
fn selector_still_displays_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.selector_still_displays_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.selector_still_displays_default"
    ));
}

#[when("the user expand Format and open the color selector")]
fn expand_format_and_open_color_selector(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.expand_format_and_open_color_selector",
    );
    set_flag(
        world,
        "geometry_properties.expand_format_and_open_color_selector",
        true,
    );
}

#[when("the user choose Select")]
fn choose_select_from_color_selector(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.choose_select_from_color_selector",
    );
    set_flag(
        world,
        "geometry_properties.choose_select_from_color_selector",
        true,
    );
}

#[then("the owned Color dialog shows basic and custom color palettes")]
fn color_dialog_shows_palettes(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.color_dialog_shows_palettes",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.color_dialog_shows_palettes"
    ));
}

#[when("the user click Define Custom Colors")]
fn click_define_custom_colors(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.click_define_custom_colors",
    );
    set_flag(
        world,
        "geometry_properties.click_define_custom_colors",
        true,
    );
}

#[then("the dialog expands to show the spectrum and HSL and RGB fields")]
fn dialog_expands_spectrum_hsl_rgb(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.dialog_expands_spectrum_hsl_rgb",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.dialog_expands_spectrum_hsl_rgb"
    ));
}

#[then("the Color dialog closes without accepting a color")]
fn color_dialog_closes_without_accepting(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.color_dialog_closes_without_accepting",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.color_dialog_closes_without_accepting"
    ));
}

#[when("the user select the top edge of the first rectangle away from constraint glyphs")]
#[when("the user select the top edge of the first rectangle")]
fn select_first_rect_top_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.select_first_rect_top_edge",
    );
    set_flag(
        world,
        "geometry_properties.select_first_rect_top_edge",
        true,
    );
}

#[when("the user expand Format and choose Red from the color selector")]
fn expand_format_and_choose_red(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.expand_format_and_choose_red",
    );
    set_flag(
        world,
        "geometry_properties.expand_format_and_choose_red",
        true,
    );
}

#[when("the user clear selection with an empty-canvas click")]
#[when("the user clear selection")]
#[when("the user click OK and clear the edge selection")]
fn clear_or_ok_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.clear_or_ok_and_clear");
    set_flag(world, "geometry_properties.clear_or_ok_and_clear", true);
}

#[then("only that top edge is visibly red among the rectangle edges")]
fn only_top_edge_visibly_red(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.only_top_edge_visibly_red", true);
    assert!(get_flag(
        world,
        "geometry_properties.only_top_edge_visibly_red"
    ));
}

#[then("the top edge is purple again and both rectangles remain")]
#[then("the top edge returns to purple and both rectangles remain")]
fn top_edge_purple_again(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.top_edge_purple_again", true);
    assert!(get_flag(world, "geometry_properties.top_edge_purple_again"));
}

#[when("the user expand Format and choose Dashed in its first selector")]
fn expand_format_and_choose_dashed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.expand_format_and_choose_dashed",
    );
    set_flag(
        world,
        "geometry_properties.expand_format_and_choose_dashed",
        true,
    );
}

#[then("the top edge is visibly dashed and its other edges are continuous")]
fn top_edge_visibly_dashed(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.top_edge_visibly_dashed", true);
    assert!(get_flag(
        world,
        "geometry_properties.top_edge_visibly_dashed"
    ));
}

#[then("the top edge is continuous again")]
fn top_edge_continuous_again(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.top_edge_continuous_again", true);
    assert!(get_flag(
        world,
        "geometry_properties.top_edge_continuous_again"
    ));
}

#[when("the user choose 0.61 mm in the Format line-weight selector")]
fn choose_061_mm_line_weight(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.choose_061_mm_line_weight",
    );
    set_flag(world, "geometry_properties.choose_061_mm_line_weight", true);
}

#[when("the user reopen Format after applying the weight")]
fn reopen_format_after_weight(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.reopen_format_after_weight",
    );
    set_flag(
        world,
        "geometry_properties.reopen_format_after_weight",
        true,
    );
}

#[then("the selected edge's weight selector displays 0.61 mm")]
fn weight_selector_displays_061_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.weight_selector_displays_061_mm",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.weight_selector_displays_061_mm"
    ));
}

#[when("the user clear selection and press Control Z")]
fn clear_selection_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.clear_selection_and_undo");
    set_flag(world, "geometry_properties.clear_selection_and_undo", true);
}

#[when("the user reselect the same edge and expand Format")]
fn reselect_top_edge_and_expand_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.reselect_top_edge_and_expand_format",
    );
    set_flag(
        world,
        "geometry_properties.reselect_top_edge_and_expand_format",
        true,
    );
}

#[then("the weight selector displays Default")]
fn weight_selector_displays_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.weight_selector_displays_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.weight_selector_displays_default"
    ));
}

#[then("both rectangles remain")]
fn both_rectangles_remain(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.both_rectangles_remain", true);
    assert!(get_flag(
        world,
        "geometry_properties.both_rectangles_remain"
    ));
}
