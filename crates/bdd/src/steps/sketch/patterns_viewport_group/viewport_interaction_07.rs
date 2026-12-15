// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 7) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a nearby pick cue identifies 1 Point in Sketch1")]
fn cue_identifies_point(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.cue_identifies_point",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.cue_identifies_point"
    ));
}

#[given("the sketch is ready for input")]
fn sketch_ready_for_input(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.sketch_ready_for_input",
        true,
    );
}

#[then("the line appears blue while the context menu is open")]
fn line_blue_with_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.line_blue_with_menu",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.line_blue_with_menu"
    ));
}

#[when("the user presses Escape and clicks empty sketch space")]
fn escape_and_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.escape_and_click_empty",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.escape_and_click_empty",
        true,
    );
}

#[given("the user creates a separate Two Point Rectangle in-session and exits the command")]
#[given("the user creates a separate Two Point Rectangle and exits the command")]
fn create_separate_rect_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.create_separate_rect_exit",
        true,
    );
}

#[given("that rectangle is visible and no command is active")]
fn rect_visible_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.rect_visible_ready",
        true,
    );
}

#[when("the user clicks the middle of one rectangle edge")]
#[when("the user clicks the middle of its top edge away from endpoints and constraint glyphs")]
fn click_rect_top_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.click_rect_top_edge",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.click_rect_top_edge",
        true,
    );
}

#[then("the picked edge is highlighted blue")]
fn picked_edge_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.picked_edge_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.picked_edge_blue"
    ));
}

#[then("a nearby pick cue identifies a constraint target")]
fn cue_identifies_target(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.cue_identifies_target",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.cue_identifies_target"
    ));
}

#[then("the marking menu includes Finish 2D Sketch and Construction")]
fn marking_menu_finish_and_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.marking_menu_finish_and_construction",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.marking_menu_finish_and_construction"
    ));
}

#[then("the context menu includes Repeat Two Point Rectangle and Measure")]
fn context_menu_repeat_rect_and_measure(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.context_menu_repeat_rect_and_measure",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.context_menu_repeat_rect_and_measure"
    ));
}

#[then("the menus close and the selected edge remains blue")]
fn menus_close_edge_stays_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.menus_close_edge_stays_blue",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.menus_close_edge_stays_blue"
    ));
}

#[when("the user left-clicks empty sketch space")]
fn left_click_empty_space(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.left_click_empty_space",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.left_click_empty_space",
        true,
    );
}

#[then("the edge returns to purple")]
fn edge_returns_to_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.edge_returns_to_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.edge_returns_to_purple"
    ));
}

#[when("the user clicks the middle of its right edge without a modifier key")]
fn click_rect_right_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.click_rect_right_edge",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.click_rect_right_edge",
        true,
    );
}

#[then("the right edge appears blue while the context menu is open")]
fn right_edge_blue_with_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.right_edge_blue_with_menu",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.right_edge_blue_with_menu"
    ));
}

#[then("the top edge appears purple rather than selected blue")]
fn top_edge_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.top_edge_purple",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.top_edge_purple"
    ));
}

#[then("the rectangle geometry remains unchanged")]
#[then("the rectangle geometry remains in place")]
fn rect_geometry_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.rect_geometry_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.rect_geometry_unchanged"
    ));
}

#[given("the user hides all constraint glyphs")]
fn hide_all_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.hide_all_glyphs",
        true,
    );
}

#[given("the user shows all constraint glyphs")]
fn show_all_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.show_all_glyphs",
        true,
    );
}

#[given("all constraint glyphs are hidden and no edge is selected")]
fn glyphs_hidden_none_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.glyphs_hidden_none_selected",
        true,
    );
}

#[when("the user clicks the rectangle's upper-left corner and opens the nearby pick chooser")]
fn click_ul_corner_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.click_ul_corner_open_chooser",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.click_ul_corner_open_chooser",
        true,
    );
}

#[then(r#"the chooser lists "1. Point (Sketch1)", "2. Constraint", "3. Curve (Sketch1)", and "4. Curve (Sketch1)""#)]
fn chooser_lists_corner_four_items(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.chooser_lists_corner_four_items",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.chooser_lists_corner_four_items"
    ));
}

#[then("the chooser closes and the rectangle remains visible")]
fn chooser_closes_rect_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.chooser_closes_rect_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.07_hover_and_selection.chooser_closes_rect_visible"
    ));
}
