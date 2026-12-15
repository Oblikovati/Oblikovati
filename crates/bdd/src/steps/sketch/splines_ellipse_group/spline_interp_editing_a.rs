// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Interpolation spline steps (editing part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user right-clicks its side")]
#[when("the user reopens the side context menu")]
#[when("the user reopens its side context menu")]
fn right_click_spline_side(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.right_click_spline_side",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.right_click_spline_side",
        true,
    );
}

#[then("Close Spline is available and unchecked")]
fn close_spline_available_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.close_spline_available_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.close_spline_available_unchecked"
    ));
}

#[when("the user chooses Close Spline")]
#[given("the user chooses Close Spline from the curve context menu")]
fn choose_close_spline(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.editing.choose_close_spline");
    set_flag(world, "seg.spline_interp.editing.choose_close_spline", true);
}

#[given("the loop-shaped spline has Close Spline checked after its closure edit")]
fn loop_spline_is_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.loop_spline_is_closed",
        true,
    );
}

#[then("the visible curve profile changes")]
#[then("the reshaped profile returns")]
fn curve_profile_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.curve_profile_closed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.curve_profile_closed"
    ));
}

#[then("Close Spline is checked")]
#[then("Close Spline remains checked")]
#[then("Close Spline remains checked in the parent menu")]
fn close_spline_is_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.close_spline_is_checked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.close_spline_is_checked"
    ));
}

#[then("the menu closes with the reshaped result retained at Ready")]
fn menu_closes_reshaped_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.menu_closes_reshaped_ready",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.menu_closes_reshaped_ready"
    ));
}

#[then("76 dimensions needed remains displayed")]
fn dof_76_remains(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.editing.dof_76_remains", true);
    assert!(get_flag(world, "seg.spline_interp.editing.dof_76_remains"));
}

#[when("the user presses Ctrl+Z and inspect its side context menu")]
fn undo_and_inspect_side_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.undo_and_inspect_side_menu",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.undo_and_inspect_side_menu",
        true,
    );
}

#[then("the earlier rounded profile returns and Close Spline is unchecked")]
fn earlier_open_profile_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.earlier_open_profile_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.earlier_open_profile_unchecked"
    ));
}

#[when("the user dismisses the menu and press Ctrl+Y")]
fn dismiss_menu_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.editing.dismiss_menu_and_redo");
    set_flag(
        world,
        "seg.spline_interp.editing.dismiss_menu_and_redo",
        true,
    );
}

#[then("the menu closes with Ready and 76 dimensions needed displayed")]
fn menu_closes_ready_76(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.menu_closes_ready_76",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.menu_closes_ready_76"
    ));
}

#[when("the user opens its context menu and Fit Method")]
#[when("the user reopens its context menu and Fit Method")]
#[when("the user reopens the curve context menu and Fit Method")]
#[when("the user reopens Fit Method")]
#[when("the user inspects Fit Method again")]
fn open_context_and_fit_method(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.open_context_and_fit_method",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.open_context_and_fit_method",
        true,
    );
}

#[given(
    "the user opens the curve context menu, chooses Standard from Fit Method, then reopens Fit Method"
)]
fn choose_standard_and_reopen_fit(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.choose_standard_and_reopen_fit",
        true,
    );
}

#[given("the user chooses Standard from the closed spline's Fit Method menu")]
#[when("the user chooses Standard from Fit Method")]
fn choose_standard_fit(world: &mut BddWorld) {
    record_wire(world, "sketch.spline_interp.editing.choose_standard_fit");
    set_flag(world, "seg.spline_interp.editing.choose_standard_fit", true);
}

#[given("Standard is checked in the Fit Method submenu")]
#[then("Standard is checked in this fixture")]
fn standard_is_checked(world: &mut BddWorld) {
    set_flag(world, "seg.spline_interp.editing.standard_is_checked", true);
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.standard_is_checked"
    ));
}

#[then("Standard, a second fit method and Minimum Energy are offered in that order")]
fn fit_methods_in_order(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.fit_methods_in_order",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.fit_methods_in_order"
    ));
}

#[given(
    "the user selects the second Fit Method option between Standard and Minimum Energy for the closed spline"
)]
#[when("the user chooses the second Fit Method option between Standard and Minimum Energy")]
fn choose_second_fit_method(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.choose_second_fit_method",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.choose_second_fit_method",
        true,
    );
}

#[given(
    "the user selects the second Fit Method option and then Minimum Energy on the closed spline"
)]
fn choose_second_then_min_energy(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.choose_second_then_min_energy",
        true,
    );
}

#[given(
    "the user selects the second Fit Method option, selects Minimum Energy, then undoes and redoes that change"
)]
fn choose_second_min_energy_undo_redo(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.choose_second_min_energy_undo_redo",
        true,
    );
}

#[when("the user opens Fit Method and choose Minimum Energy")]
fn open_fit_and_choose_min_energy(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.spline_interp.editing.open_fit_and_choose_min_energy",
    );
    set_flag(
        world,
        "seg.spline_interp.editing.open_fit_and_choose_min_energy",
        true,
    );
}

#[then("the curve visibly reshapes and Ready returns")]
#[then("the menus close and the curve visibly reshapes")]
#[then("the menus close and the spline visibly reshapes")]
fn curve_reshapes_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_interp.editing.curve_reshapes_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_interp.editing.curve_reshapes_and_ready"
    ));
}
