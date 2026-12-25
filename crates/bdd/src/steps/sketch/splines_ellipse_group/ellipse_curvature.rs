// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/curvature.rs`, #4306, #4430).

use super::{curvature_window, ellipse_pick};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the rotated ellipse has no curvature comb visible")]
fn no_initial_comb(world: &mut BddWorld) {
    ellipse_pick::ready(world);
    curvature_window::is_visible(world, false);
}

#[given("the user enables Display Curvature on the ellipse")]
#[when("the user right-click its curve and choose Display Curvature")]
fn enable_curvature(world: &mut BddWorld) {
    curvature_window::show(world);
}

#[then("a green comb appears around the ellipse")]
fn green_comb_is_drawn(world: &mut BddWorld) {
    curvature_window::is_visible(world, true);
}

#[when("the user right-click its curve again")]
fn open_curve_menu(world: &mut BddWorld) {
    curvature_window::open_menu(world);
}

#[then("Display Curvature is checked and Setup Curvature Display is offered")]
fn checked_with_settings(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display Curvature"], true);
    expect::text_shown(world, &["Setup Curvature Display"]);
}

#[when("the user click the checked Display Curvature option")]
fn toggle_curvature_off(world: &mut BddWorld) {
    curvature_window::click_show(world);
}

#[when("the user right-click the ellipse and select the checked Display Curvature option")]
fn open_menu_and_toggle_off(world: &mut BddWorld) {
    curvature_window::open_menu(world);
    expect::widget_checked(world, &["Display Curvature"], true);
    curvature_window::click_show(world);
}

#[then("the comb disappears and the ellipse remains visible")]
fn only_ellipse_remains(world: &mut BddWorld) {
    curvature_window::is_visible(world, false);
    ellipse_pick::remains(world);
}
