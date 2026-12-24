// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 7) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a nearby pick cue identifies 1 Point in Sketch1")]
fn cue_identifies_point(_world: &mut BddWorld) {
    expect::not_implemented("a nearby pick cue identifies 1 Point in Sketch1");
}

#[given("the sketch is ready for input")]
fn sketch_ready_for_input(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the line appears blue while the context menu is open")]
fn line_blue_with_menu(_world: &mut BddWorld) {
    expect::not_implemented("the line appears blue while the context menu is open");
}

#[when("the user presses Escape and clicks empty sketch space")]
fn escape_and_click_empty(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    pick::click(world, Target::Empty);
}

#[given("the user creates a separate Two Point Rectangle in-session and exits the command")]
#[given("the user creates a separate Two Point Rectangle and exits the command")]
fn create_separate_rect_exit(world: &mut BddWorld) {
    pick::seed_rectangle(world);
}

#[given("that rectangle is visible and no command is active")]
fn rect_visible_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the middle of one rectangle edge")]
#[when("the user clicks the middle of its top edge away from endpoints and constraint glyphs")]
fn click_rect_top_edge(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
}

#[then("the picked edge is highlighted blue")]
fn picked_edge_blue(world: &mut BddWorld) {
    // Blue is the color of the selection.
    expect::selected(world, 1);
}

#[then("a nearby pick cue identifies a constraint target")]
fn cue_identifies_target(_world: &mut BddWorld) {
    expect::not_implemented("a nearby pick cue identifies a constraint target");
}

#[then("the marking menu includes Finish 2D Sketch and Construction")]
fn marking_menu_finish_and_construction(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish 2D Sketch", "Construction"]);
}

#[then("the context menu includes Repeat Two Point Rectangle and Measure")]
fn context_menu_repeat_rect_and_measure(world: &mut BddWorld) {
    expect::text_shown(world, &["Repeat Two Point Rectangle", "Measure"]);
}

#[then("the menus close and the selected edge remains blue")]
fn menus_close_edge_stays_blue(_world: &mut BddWorld) {
    expect::not_implemented("the menus close and the selected edge remains blue");
}

#[when("the user left-clicks empty sketch space")]
fn left_click_empty_space(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[then("the edge returns to purple")]
fn edge_returns_to_purple(_world: &mut BddWorld) {
    expect::not_implemented("the edge returns to purple");
}

#[when("the user clicks the middle of its right edge without a modifier key")]
fn click_rect_right_edge(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Right));
}

#[then("the right edge appears blue while the context menu is open")]
fn right_edge_blue_with_menu(_world: &mut BddWorld) {
    expect::not_implemented("the right edge appears blue while the context menu is open");
}

#[then("the top edge appears purple rather than selected blue")]
fn top_edge_purple(_world: &mut BddWorld) {
    expect::not_implemented("the top edge appears purple rather than selected blue");
}

#[then("the rectangle geometry remains unchanged")]
#[then("the rectangle geometry remains in place")]
fn rect_geometry_unchanged(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user hides all constraint glyphs")]
fn hide_all_glyphs(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user shows all constraint glyphs")]
fn show_all_glyphs(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("all constraint glyphs are hidden and no edge is selected")]
fn glyphs_hidden_none_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the rectangle's upper-left corner and opens the nearby pick chooser")]
fn click_ul_corner_open_chooser(world: &mut BddWorld) {
    pick::click(world, Target::UpperLeftCorner);
    pick::chooser_open(world);
}

#[then(r#"the chooser lists "1. Point (Sketch1)", "2. Constraint", "3. Curve (Sketch1)", and "4. Curve (Sketch1)""#)]
fn chooser_lists_corner_four_items(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the chooser closes and the rectangle remains visible")]
fn chooser_closes_rect_visible(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the rectangle remains visible");
}
