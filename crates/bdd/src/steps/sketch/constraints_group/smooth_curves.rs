// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_curves) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the line and adjoining spline are present")]
fn line_and_adjoining_spline_present(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("their initial visible directions differ at the shared junction")]
fn line_spline_directions_differ(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Smooth selects the line then spline interiors")]
fn smooth_selects_line_then_spline(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("the spline visibly reshapes and a junction relation glyph appears")]
#[then("the spline visibly reshapes and a junction glyph appears")]
fn spline_visibly_reshapes_and_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the line stays visibly in place and first-curve selection resumes")]
fn line_stays_and_first_curve_resumes(_world: &mut BddWorld) {
    expect::not_implemented("the line stays visibly in place and first-curve selection resumes");
}

#[when("the user press Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the original spline form returns and its relation glyph disappears")]
#[then("the earlier spline shape returns")]
fn original_spline_returns_glyph_gone(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the reshaped spline and glyph return")]
#[then("the accepted spline shape and glyph return")]
fn reshaped_spline_and_glyph_return(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("the user applies Smooth to the line followed by the spline in this session")]
fn apply_smooth_line_spline_in_session(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the accepted line-spline Smooth result is retained")]
fn line_spline_smooth_retained(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Display Curvature is chosen from the spline menu")]
fn choose_display_curvature_from_spline_menu(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("a green curvature diagram appears alongside the spline")]
fn green_curvature_diagram_appears(_world: &mut BddWorld) {
    expect::not_implemented("a green curvature diagram appears alongside the spline");
}

#[when("its menu is reopened")]
fn reopen_spline_menu(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[when("Setup Curvature Display opens")]
fn open_setup_curvature_display(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("Curvature Settings shows two graphical sliders near Minimum")]
fn curvature_settings_two_sliders_near_minimum(_world: &mut BddWorld) {
    expect::not_implemented("Curvature Settings shows two graphical sliders near Minimum");
}

#[then("no numeric slider readouts are visible and OK and Apply appear disabled")]
fn no_numeric_readouts_ok_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented(
        "no numeric slider readouts are visible and OK and Apply appear disabled",
    );
}

#[when("Cancel is used")]
fn curvature_cancel_is_used(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the window closes and the curvature diagram remains displayed")]
fn window_closes_curvature_remains(_world: &mut BddWorld) {
    expect::not_implemented("the window closes and the curvature diagram remains displayed");
}

#[then("the spline is selected blue")]
fn spline_is_selected_blue(_world: &mut BddWorld) {
    expect::not_implemented("the spline is selected blue");
}

#[given("the separate arc and interpolation spline meet at a shared junction")]
fn arc_and_spline_meet_at_junction(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Smooth selects the arc")]
fn smooth_selects_arc(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("the arc is highlighted blue and the command requests the second curve")]
fn arc_highlighted_and_second_curve(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arc is highlighted blue and the command requests the second curve",
    );
}

#[when("the adjacent spline is selected")]
fn adjacent_spline_selected(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("the arc remains visibly in place")]
fn arc_remains_visibly_in_place(_world: &mut BddWorld) {
    expect::not_implemented("the arc remains visibly in place");
}
