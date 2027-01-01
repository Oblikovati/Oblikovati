// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 7) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const PICKED: &str = "viewport edge";

#[then("a nearby pick cue identifies 1 Point in Sketch1")]
fn cue_identifies_point(world: &mut BddWorld) {
    pick::cue_is_shown(world, "Point");
}

#[given("the sketch is ready for input")]
fn sketch_ready_for_input(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the line appears blue while the context menu is open")]
fn line_blue_with_menu(world: &mut BddWorld) {
    expect::menu_open(world, true);
    view::selected(world, Target::Line);
}

#[when("the user presses Escape and clicks empty sketch space")]
fn escape_and_click_empty(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    pick::click(world, Target::Empty);
}

#[given("the user creates a separate Two Point Rectangle in-session and exits the command")]
#[given("the user creates a separate Two Point Rectangle and exits the command")]
fn create_separate_rect_exit(world: &mut BddWorld) {
    pick::draw_rectangle(world);
}

#[given("that rectangle is visible and no command is active")]
fn rect_visible_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

/// The bottom edge, because the mark of its Horizontal relation is on its middle.
#[when("the user clicks the middle of one rectangle edge")]
fn click_middle_with_mark(world: &mut BddWorld) {
    world.sketch.kv.insert(PICKED.into(), "bottom".into());
    pick::look_at_sketch(world);
    let (shapes, _) = pick::screen_sketch(world);
    let [from, to] = shapes.edge_line(Side::Bottom).expect("the bottom edge");
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0);
    world
        .click_at(pick::rounded(middle))
        .expect("click the middle");
}

/// The edge that the last step clicked.
fn picked_edge(world: &BddWorld) -> Target {
    let is_bottom = world.sketch.kv.contains_key(PICKED);
    Target::Edge(if is_bottom { Side::Bottom } else { Side::Top })
}

#[when("the user clicks the middle of its top edge away from endpoints and constraint glyphs")]
fn click_rect_top_edge(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
}

#[then("the picked edge is highlighted blue")]
fn picked_edge_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    let edge = picked_edge(world);
    view::selected(world, edge);
}

#[then("a nearby pick cue identifies a constraint target")]
fn cue_identifies_target(world: &mut BddWorld) {
    view::cue_names(world, "Constraint");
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
fn menus_close_edge_stays_blue(world: &mut BddWorld) {
    expect::menu_open(world, false);
    let edge = picked_edge(world);
    pick::target_has_selection_color(world, edge, true);
}

#[when("the user left-clicks empty sketch space")]
fn left_click_empty_space(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[then("the edge returns to purple")]
fn edge_returns_to_purple(world: &mut BddWorld) {
    expect::selected(world, 0);
    let edge = picked_edge(world);
    pick::target_has_selection_color(world, edge, false);
}

#[when("the user clicks the middle of its right edge without a modifier key")]
fn click_rect_right_edge(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Right));
}

#[then("the right edge appears blue while the context menu is open")]
fn right_edge_blue_with_menu(world: &mut BddWorld) {
    expect::menu_open(world, true);
    view::selected(world, Target::Edge(Side::Right));
}

#[then("the top edge appears purple rather than selected blue")]
fn top_edge_purple(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Edge(Side::Top), false);
}

#[then("the rectangle geometry remains unchanged")]
#[then("the rectangle geometry remains in place")]
fn rect_geometry_unchanged(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("the user hides all constraint glyphs")]
fn hide_all_glyphs(world: &mut BddWorld) {
    view::show_marks(world, false);
}

#[given("the user shows all constraint glyphs")]
fn show_all_glyphs(world: &mut BddWorld) {
    view::show_marks(world, true);
}

#[given("all constraint glyphs are hidden and no edge is selected")]
fn glyphs_hidden_none_selected(world: &mut BddWorld) {
    view::show_marks(world, false);
    expect::selected(world, 0);
}

#[when("the user clicks the rectangle's upper-left corner and opens the nearby pick chooser")]
fn click_ul_corner_open_chooser(world: &mut BddWorld) {
    pick::click(world, Target::UpperLeftCorner);
    pick::chooser_open(world);
}

#[then(r#"the chooser lists "1. Point (Sketch1)", "2. Constraint", "3. Curve (Sketch1)", and "4. Curve (Sketch1)""#)]
fn chooser_lists_corner_four_items(world: &mut BddWorld) {
    view::list_at_junction(world, 2);
}

#[then("the chooser closes and the rectangle remains visible")]
fn chooser_closes_rect_visible(world: &mut BddWorld) {
    pick::chooser_closed(world);
    trace::is_unchanged(world);
}
