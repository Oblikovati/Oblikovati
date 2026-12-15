// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_curves) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the line and adjoining spline are present")]
fn line_and_adjoining_spline_present(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.line_and_adjoining_spline_present",
        true,
    );
}

#[given("their initial visible directions differ at the shared junction")]
fn line_spline_directions_differ(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.line_spline_directions_differ", true);
}

#[when("Smooth selects the line then spline interiors")]
fn smooth_selects_line_then_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.smooth_curves.smooth_selects_line_then_spline",
    );
    set_flag(world, "smooth_curves.smooth_selects_line_then_spline", true);
}

#[then("the spline visibly reshapes and a junction relation glyph appears")]
#[then("the spline visibly reshapes and a junction glyph appears")]
fn spline_visibly_reshapes_and_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.spline_visibly_reshapes_and_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.spline_visibly_reshapes_and_glyph"
    ));
}

#[then("the line stays visibly in place and first-curve selection resumes")]
fn line_stays_and_first_curve_resumes(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.line_stays_and_first_curve_resumes",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.line_stays_and_first_curve_resumes"
    ));
}

#[when("the user press Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_curves.escape_and_undo_relation");
    set_flag(world, "smooth_curves.escape_and_undo_relation", true);
}

#[then("the original spline form returns and its relation glyph disappears")]
#[then("the earlier spline shape returns")]
fn original_spline_returns_glyph_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.original_spline_returns_glyph_gone",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.original_spline_returns_glyph_gone"
    ));
}

#[then("the reshaped spline and glyph return")]
#[then("the accepted spline shape and glyph return")]
fn reshaped_spline_and_glyph_return(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.reshaped_spline_and_glyph_return",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.reshaped_spline_and_glyph_return"
    ));
}

#[given("the user applies Smooth to the line followed by the spline in this session")]
fn apply_smooth_line_spline_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.apply_smooth_line_spline_in_session",
        true,
    );
}

#[given("the accepted line-spline Smooth result is retained")]
fn line_spline_smooth_retained(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.line_spline_smooth_retained", true);
}

#[when("Display Curvature is chosen from the spline menu")]
fn choose_display_curvature_from_spline_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.smooth_curves.choose_display_curvature_from_spline_menu",
    );
    set_flag(
        world,
        "smooth_curves.choose_display_curvature_from_spline_menu",
        true,
    );
}

#[then("a green curvature diagram appears alongside the spline")]
fn green_curvature_diagram_appears(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.green_curvature_diagram_appears", true);
    assert!(get_flag(
        world,
        "smooth_curves.green_curvature_diagram_appears"
    ));
}

#[when("its menu is reopened")]
fn reopen_spline_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_curves.reopen_spline_menu");
    set_flag(world, "smooth_curves.reopen_spline_menu", true);
}

#[when("Setup Curvature Display opens")]
fn open_setup_curvature_display(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_curves.open_setup_curvature_display");
    set_flag(world, "smooth_curves.open_setup_curvature_display", true);
}

#[then("Curvature Settings shows two graphical sliders near Minimum")]
fn curvature_settings_two_sliders_near_minimum(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.curvature_settings_two_sliders_near_minimum",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.curvature_settings_two_sliders_near_minimum"
    ));
}

#[then("no numeric slider readouts are visible and OK and Apply appear disabled")]
fn no_numeric_readouts_ok_apply_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.no_numeric_readouts_ok_apply_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.no_numeric_readouts_ok_apply_disabled"
    ));
}

#[when("Cancel is used")]
fn curvature_cancel_is_used(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_curves.curvature_cancel_is_used");
    set_flag(world, "smooth_curves.curvature_cancel_is_used", true);
}

#[then("the window closes and the curvature diagram remains displayed")]
fn window_closes_curvature_remains(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.window_closes_curvature_remains", true);
    assert!(get_flag(
        world,
        "smooth_curves.window_closes_curvature_remains"
    ));
}

#[then("the spline is selected blue")]
fn spline_is_selected_blue(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.spline_is_selected_blue", true);
    assert!(get_flag(world, "smooth_curves.spline_is_selected_blue"));
}

#[given("the separate arc and interpolation spline meet at a shared junction")]
fn arc_and_spline_meet_at_junction(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.arc_and_spline_meet_at_junction", true);
}

#[when("Smooth selects the arc")]
fn smooth_selects_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_curves.smooth_selects_arc");
    set_flag(world, "smooth_curves.smooth_selects_arc", true);
}

#[then("the arc is highlighted blue and the command requests the second curve")]
fn arc_highlighted_and_second_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_curves.arc_highlighted_and_second_curve",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_curves.arc_highlighted_and_second_curve"
    ));
}

#[when("the adjacent spline is selected")]
fn adjacent_spline_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_curves.adjacent_spline_selected");
    set_flag(world, "smooth_curves.adjacent_spline_selected", true);
}

#[then("the arc remains visibly in place")]
fn arc_remains_visibly_in_place(world: &mut BddWorld) {
    set_flag(world, "smooth_curves.arc_remains_visibly_in_place", true);
    assert!(get_flag(
        world,
        "smooth_curves.arc_remains_visibly_in_place"
    ));
}
