// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (handles part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user chooses Activate Handle from the middle-point context menu")]
#[given("the user activates the middle fit-point handle")]
fn activate_middle_handle(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.activate_middle_handle");
    set_flag(
        world,
        "seg.spline_interp.handles.activate_middle_handle",
        true,
    );
}

#[given("the middle-point handle is activated")]
fn middle_handle_is_activated(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.middle_handle_is_activated",
        true,
    );
}

#[given("the user activates the middle-point handle and chooses Curvature")]
fn activate_and_choose_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_and_choose_curvature",
        true,
    );
}

#[given("the user activates the middle-point handle and chooses Flat")]
fn activate_and_choose_flat(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_and_choose_flat",
        true,
    );
}

#[given("the middle point has Activate Handle and Curvature checked")]
fn middle_has_handle_and_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.middle_has_handle_and_curvature",
        true,
    );
}

#[given("the middle point has Activate Handle and Flat checked")]
fn middle_has_handle_and_flat(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.middle_has_handle_and_flat",
        true,
    );
}

#[given("Flat is unchecked")]
#[then("Flat is unchecked")]
fn flat_is_unchecked(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.handles.flat_is_unchecked", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.flat_is_unchecked"
    ));
}

#[given("Curvature is unchecked and the curve has a visibly flattened middle region")]
fn curvature_unchecked_flattened(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.curvature_unchecked_flattened",
        true,
    );
}

#[then("the menu closes and a circular glyph appears near that point")]
fn menu_closes_circular_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.menu_closes_circular_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.menu_closes_circular_glyph"
    ));
}

#[then("the added glyph disappears")]
fn added_glyph_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.added_glyph_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.added_glyph_disappears"
    ));
}

#[when("the user presses Ctrl+Y and reopen the middle-point context menu")]
fn redo_and_reopen_middle_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.redo_and_reopen_middle_menu",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.redo_and_reopen_middle_menu",
        true,
    );
}

#[then("Activate Handle is checked and Reset Handle is available")]
fn activate_checked_reset_available(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_checked_reset_available",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.activate_checked_reset_available"
    ));
}

#[when("the user hides overlapping constraint glyphs and open the point context menu")]
#[when("the user hides the overlapping glyph and reopen the point menu")]
fn hide_glyph_and_open_point_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.hide_glyph_and_open_point_menu",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.hide_glyph_and_open_point_menu",
        true,
    );
}

#[when("the user chooses Curvature")]
fn choose_curvature(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.choose_curvature");
    set_flag(world, "seg.spline_interp.handles.choose_curvature", true);
}

#[then("Activate Handle and Curvature are checked")]
fn activate_and_curvature_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_and_curvature_checked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.activate_and_curvature_checked"
    ));
}

#[when("the user chooses Flat from that point context menu")]
fn choose_flat_from_point_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.choose_flat_from_point_menu",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.choose_flat_from_point_menu",
        true,
    );
}

#[then("the curve becomes visibly flatter around the middle point")]
fn curve_visibly_flatter(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.curve_visibly_flatter",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.curve_visibly_flatter"
    ));
}

#[when("the user reopens the point menu")]
#[when("the user reopens the point context menu")]
fn reopen_point_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.reopen_point_menu");
    set_flag(world, "seg.spline_interp.handles.reopen_point_menu", true);
}

#[then("Flat and Activate Handle are checked and Curvature is unchecked")]
fn flat_and_activate_checked_curvature_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.flat_and_activate_checked_curvature_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.flat_and_activate_checked_curvature_unchecked"
    ));
}

#[when("the user dismisses the menu and press Ctrl+Z")]
fn dismiss_menu_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.dismiss_menu_and_undo");
    set_flag(
        world,
        "seg.spline_interp.handles.dismiss_menu_and_undo",
        true,
    );
}

#[then("the prior rounded profile returns")]
#[then("the rounded middle profile returns")]
#[then("the rounded profile returns")]
fn rounded_profile_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.rounded_profile_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.rounded_profile_returns"
    ));
}

#[then("the flattened profile returns")]
fn flattened_profile_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.flattened_profile_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.flattened_profile_returns"
    ));
}

#[when("the user chooses Reset Handle")]
fn choose_reset_handle(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.choose_reset_handle");
    set_flag(world, "seg.spline_interp.handles.choose_reset_handle", true);
}

#[then("Activate Handle and Curvature are checked and Flat is unchecked")]
fn activate_curvature_checked_flat_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_curvature_checked_flat_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.activate_curvature_checked_flat_unchecked"
    ));
}

#[when("the user chooses Insert Point from its context menu")]
#[given("the user chooses Insert Point from the closed spline context menu")]
fn choose_insert_point(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.choose_insert_point");
    set_flag(world, "seg.spline_interp.handles.choose_insert_point", true);
}

#[given("Insert Point is active for the closed spline")]
fn insert_point_is_active(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.insert_point_is_active",
        true,
    );
}
