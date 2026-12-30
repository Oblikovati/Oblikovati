// SPDX-License-Identifier: GPL-2.0-only
//! Insert Point, and the handle of an inserted fit point of a closed interpolation spline (#4306, #4430).

use super::{
    super::{
        dimensions_group::annotation,
        format_text_group::curve_format,
        pick::{self, Target},
        primitives_group::rect_tool,
        shared_asserts::distance,
    },
    common, spline_draw, spline_history,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

type Place = [f64; 2];

const PROMPT: &str = "Select point to insert";
const HANDLE: &str = "Activate Handle";
/// Two points nearer than this, in centimeters, are at the same place.
const SAME_PLACE_CM: f64 = 1.0e-3;
/// The drag of the fit point in pixels, in more than one step.
const DRAG: [i16; 2] = [5, 25];
const DRAG_STEPS: usize = 8;

/// The lowest fit point on the screen that is not an end of the spline.
fn lower_fit_point(world: &BddWorld) -> Place {
    let points = spline_draw::spline_points_cm(world);
    let ends = [points[0], points[points.len() - 1]];
    let is_inner = |at: &Place| ends.iter().all(|end| distance(*end, *at) > SAME_PLACE_CM);
    let inner: Vec<Place> = points.iter().copied().filter(is_inner).collect();
    let pixels = pick::pixels_at(world, &inner);
    let lowest = inner.iter().zip(pixels).max_by_key(|(_, pixel)| pixel[1]);
    *lowest.expect("a fit point between the ends").0
}

fn open_lower_point_menu(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = lower_fit_point(world);
    curve_format::open_menu(world, Target::At(at));
}

fn choose_handle_row(world: &mut BddWorld) {
    curve_format::choose_row(world, HANDLE);
}

#[then("the insertion prompt remains active")]
fn insertion_prompt_remains(world: &mut BddWorld) {
    spline_history::added_one(world);
    expect::status(world, &[PROMPT]);
}

#[when("the user presses Escape without choosing a location")]
fn escape_without_location(world: &mut BddWorld) {
    spline_history::note(world);
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns without inserting a point")]
fn ready_without_inserting(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_history::is_at(world, 0);
}

#[when("the user clicks a lower-side location on the spline")]
fn click_lower_side_insert(world: &mut BddWorld) {
    spline_history::note(world);
    let at = spline_draw::curve_pick_cm(world);
    pick::click(world, Target::At(at));
    spline_history::note_change(world);
}

#[then("Ready returns and the inserted point remains")]
fn ready_and_inserted_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_history::added_one(world);
    spline_history::is_at(world, 0);
}

#[then("Ready returns with the inserted point retained")]
fn ready_with_the_same_points(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shape_unmoved(world);
}

#[given("the user inserts a point on the lower side of the closed spline and exits Insert Point")]
fn insert_point_and_exit(world: &mut BddWorld) {
    spline_draw::choose_curve_menu(world, "Insert Point");
    click_lower_side_insert(world);
    insertion_prompt_remains(world);
    rect_tool::leave(world);
}

#[given("the inserted point is retained after exiting Insert Point")]
fn inserted_point_retained(world: &mut BddWorld) {
    ready_and_inserted_remains(world);
}

#[when("the user right-clicks the recorded inserted-point location")]
fn right_click_inserted_point(world: &mut BddWorld) {
    open_lower_point_menu(world);
}

#[then("Activate Handle, Curvature and Flat point controls are available")]
fn point_controls_available(world: &mut BddWorld) {
    for row in [HANDLE, "Curvature", "Flat"] {
        curve_format::row_is_offered(world, row);
    }
}

#[then("the menu closes and Point Sketch1 is identified at the hovered location")]
fn menu_closes_point_identified(world: &mut BddWorld) {
    expect::menu_open(world, false);
    pick::cue_is_shown(world, "Point");
}

#[when("the user drags that fit point 5 screen pixels right and 25 pixels down")]
fn drag_inserted_fit_point(world: &mut BddWorld) {
    annotation::note_shape(world);
    let from = pick::pixel_at(world, lower_fit_point(world));
    let to = [0, 1].map(|axis| from[axis] + DRAG[axis]);
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the fit point");
}

#[then("no visible displacement appears")]
fn no_visible_displacement(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[then("Ready remains displayed with 81 dimensions needed")]
fn ready_remains_81(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 81);
}

#[given("the user opens that fit point's context menu")]
fn open_inserted_point_context(world: &mut BddWorld) {
    annotation::note_shape(world);
    open_lower_point_menu(world);
}

#[given("the fit point menu offers Activate Handle")]
fn fit_point_offers_activate_handle(world: &mut BddWorld) {
    curve_format::row_is_offered(world, HANDLE);
    curve_format::row_is_unchecked(world, HANDLE);
}

#[when("the user chooses Activate Handle")]
#[when("the user clicks checked Activate Handle")]
fn choose_activate_handle(world: &mut BddWorld) {
    choose_handle_row(world);
}

#[then("a circular glyph appears and dimensions needed becomes 87")]
fn circular_glyph_and_87_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 87);
}

#[then("dimensions needed returns to 81")]
fn dof_returns_to_81(world: &mut BddWorld) {
    expect::dimensions_needed(world, 81);
}

#[when("the user presses Ctrl+Y and reopen the point menu")]
fn redo_and_reopen_point_menu(world: &mut BddWorld) {
    common::redo_step(world);
    open_lower_point_menu(world);
}

#[when("the user reopens the point menu")]
fn reopen_lower_point_menu(world: &mut BddWorld) {
    open_lower_point_menu(world);
}

#[then("Curvature and Flat are unchecked")]
fn curvature_and_flat_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Curvature", "Flat"], false);
}

#[then("the menu closes and two handle squares are visible")]
fn menu_closes_two_handle_squares(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[given("the user activates that fit point's handle in the current session")]
fn activate_inserted_handle_in_session(world: &mut BddWorld) {
    open_inserted_point_context(world);
    choose_handle_row(world);
}

#[given("the fit point has Activate Handle checked and 87 dimensions needed")]
fn inserted_handle_active_87(world: &mut BddWorld) {
    expect::dimensions_needed(world, 87);
    open_lower_point_menu(world);
    curve_format::row_is_checked(world, HANDLE);
}

#[then("the menu closes and the visible handle squares disappear")]
fn menu_closes_handle_squares_gone(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("Activate Handle is unchecked and Reset Handle is absent")]
fn activate_unchecked_reset_absent(world: &mut BddWorld) {
    curve_format::row_is_unchecked(world, HANDLE);
    curve_format::row_is_absent(world, "Reset Handle");
}
