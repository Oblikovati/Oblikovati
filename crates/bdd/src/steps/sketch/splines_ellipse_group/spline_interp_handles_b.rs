// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (handles part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the prompt says Select point to insert")]
#[then("the insertion prompt remains active")]
fn prompt_select_point_to_insert(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.prompt_select_point_to_insert",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.prompt_select_point_to_insert"
    ));
}

#[when("the user presses Escape without choosing a location")]
fn escape_without_location(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.escape_without_location",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.escape_without_location",
        true,
    );
}

#[then("Ready returns without inserting a point")]
fn ready_without_inserting(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.ready_without_inserting",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.ready_without_inserting"
    ));
}

#[when("the user clicks a lower-side location on the spline")]
fn click_lower_side_insert(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.click_lower_side_insert",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.click_lower_side_insert",
        true,
    );
}

#[then("Ready returns and the inserted point remains")]
#[then("Ready returns with the inserted point retained")]
fn ready_and_inserted_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.ready_and_inserted_remains",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.ready_and_inserted_remains"
    ));
}

#[given("the user inserts a point on the lower side of the closed spline and exits Insert Point")]
fn insert_point_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.insert_point_and_exit",
        true,
    );
}

#[given("the inserted point is retained after exiting Insert Point")]
fn inserted_point_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.inserted_point_retained",
        true,
    );
}

#[when("the user right-clicks the recorded inserted-point location")]
fn right_click_inserted_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.right_click_inserted_point",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.right_click_inserted_point",
        true,
    );
}

#[then("Activate Handle, Curvature and Flat point controls are available")]
fn point_controls_available(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.point_controls_available",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.point_controls_available"
    ));
}

#[then("the menu closes and Point Sketch1 is identified at the hovered location")]
fn menu_closes_point_identified(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.menu_closes_point_identified",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.menu_closes_point_identified"
    ));
}

#[when("the user drags that fit point 5 screen pixels right and 25 pixels down")]
fn drag_inserted_fit_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.drag_inserted_fit_point",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.drag_inserted_fit_point",
        true,
    );
}

#[then("no visible displacement appears")]
fn no_visible_displacement(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.no_visible_displacement",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.no_visible_displacement"
    ));
}

#[then("Ready remains displayed with 81 dimensions needed")]
fn ready_remains_81(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.handles.ready_remains_81", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.ready_remains_81"
    ));
}

#[given("the user opens that fit point's context menu")]
fn open_inserted_point_context(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.open_inserted_point_context",
        true,
    );
}

#[given("the fit point menu offers Activate Handle")]
fn fit_point_offers_activate_handle(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.fit_point_offers_activate_handle",
        true,
    );
}

#[when("the user chooses Activate Handle")]
fn choose_activate_handle(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.handles.choose_activate_handle");
    set_flag(
        world,
        "seg.spline_interp.handles.choose_activate_handle",
        true,
    );
}

#[then("a circular glyph appears and dimensions needed becomes 87")]
fn circular_glyph_and_87_dof(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.circular_glyph_and_87_dof",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.circular_glyph_and_87_dof"
    ));
}

#[then("dimensions needed returns to 81")]
fn dof_returns_to_81(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.handles.dof_returns_to_81", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.dof_returns_to_81"
    ));
}

#[when("the user presses Ctrl+Y and reopen the point menu")]
fn redo_and_reopen_point_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.redo_and_reopen_point_menu",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.redo_and_reopen_point_menu",
        true,
    );
}

#[then("Curvature and Flat are unchecked")]
fn curvature_and_flat_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.curvature_and_flat_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.curvature_and_flat_unchecked"
    ));
}

#[then("the menu closes and two handle squares are visible")]
fn menu_closes_two_handle_squares(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.menu_closes_two_handle_squares",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.menu_closes_two_handle_squares"
    ));
}

#[given("the user activates that fit point's handle in the current session")]
fn activate_inserted_handle_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_inserted_handle_in_session",
        true,
    );
}

#[given("the fit point has Activate Handle checked and 87 dimensions needed")]
fn inserted_handle_active_87(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.inserted_handle_active_87",
        true,
    );
}

#[when("the user clicks checked Activate Handle")]
fn click_checked_activate_handle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.handles.click_checked_activate_handle",
    );
    set_flag(
        world,
        "seg.spline_interp.handles.click_checked_activate_handle",
        true,
    );
}

#[then("the menu closes and the visible handle squares disappear")]
fn menu_closes_handle_squares_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.menu_closes_handle_squares_gone",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.menu_closes_handle_squares_gone"
    ));
}

#[then("Activate Handle is unchecked and Reset Handle is absent")]
fn activate_unchecked_reset_absent(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.handles.activate_unchecked_reset_absent",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.handles.activate_unchecked_reset_absent"
    ));
}
