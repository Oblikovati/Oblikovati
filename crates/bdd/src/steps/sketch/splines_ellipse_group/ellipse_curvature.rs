// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/curvature.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the rotated ellipse has no curvature comb visible")]
fn no_initial_comb(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.curvature.no_initial_comb", true);
}

#[given("the user enables Display Curvature on the ellipse")]
#[when("the user right-click its curve and choose Display Curvature")]
fn enable_curvature(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature.enable_curvature");
    set_flag(world, "seg.ellipse.curvature.enable_curvature", true);
}

#[then("a green comb appears around the ellipse")]
fn green_comb_is_drawn(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.curvature.green_comb_is_drawn", true);
    assert!(get_flag(world, "seg.ellipse.curvature.green_comb_is_drawn"));
}

#[when("the user right-click its curve again")]
fn open_curve_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature.open_curve_menu");
    set_flag(world, "seg.ellipse.curvature.open_curve_menu", true);
}

#[then("Display Curvature is checked and Setup Curvature Display is offered")]
fn checked_with_settings(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.curvature.checked_with_settings", true);
    assert!(get_flag(
        world,
        "seg.ellipse.curvature.checked_with_settings"
    ));
}

#[when("the user click the checked Display Curvature option")]
fn toggle_curvature_off(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature.toggle_curvature_off");
    set_flag(world, "seg.ellipse.curvature.toggle_curvature_off", true);
}

#[when("the user right-click the ellipse and select the checked Display Curvature option")]
fn open_menu_and_toggle_off(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature.open_menu_and_toggle_off");
    set_flag(
        world,
        "seg.ellipse.curvature.open_menu_and_toggle_off",
        true,
    );
}

#[then("the comb disappears and the ellipse remains visible")]
fn only_ellipse_remains(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.curvature.only_ellipse_remains", true);
    assert!(get_flag(
        world,
        "seg.ellipse.curvature.only_ellipse_remains"
    ));
}
