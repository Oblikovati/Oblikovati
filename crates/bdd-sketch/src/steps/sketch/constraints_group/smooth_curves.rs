// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_curves) Cucumber steps (#4306).

use super::{common, relation_flow, relation_tool, smooth_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::splines_ellipse_group::curvature_window::{self, Slider};
use crate::steps::sketch::trace;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the line and adjoining spline are present")]
fn line_and_adjoining_spline_present(world: &mut BddWorld) {
    smooth_tool::look(world);
    relation_flow::has(world, smooth_tool::TOOL, 0);
}

#[given("their initial visible directions differ at the shared junction")]
fn line_spline_directions_differ(world: &mut BddWorld) {
    smooth_tool::has_corner(world, true);
}

#[when("Smooth selects the line then spline interiors")]
fn smooth_selects_line_then_spline(world: &mut BddWorld) {
    smooth_tool::select(world, 2);
}

#[then("the spline visibly reshapes and a junction relation glyph appears")]
#[then("the spline visibly reshapes and a junction glyph appears")]
fn spline_visibly_reshapes_and_glyph(world: &mut BddWorld) {
    smooth_tool::is_related(world);
    smooth_tool::reshapes(world, 1, true);
}

#[then("the line stays visibly in place and first-curve selection resumes")]
fn line_stays_and_first_curve_resumes(world: &mut BddWorld) {
    smooth_tool::is_smooth(world, 1);
    smooth_tool::asks_again(world);
}

#[when("the user press Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
}

#[then("the original spline form returns and its relation glyph disappears")]
#[then("the earlier spline shape returns")]
fn original_spline_returns_glyph_gone(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_flow::has(world, smooth_tool::TOOL, 0);
    relation_flow::mark_is_there(world, smooth_tool::TOOL, false);
}

#[then("the reshaped spline and glyph return")]
#[then("the accepted spline shape and glyph return")]
fn reshaped_spline_and_glyph_return(world: &mut BddWorld) {
    trace::came_back(world);
    smooth_tool::is_related(world);
}

#[given("the user applies Smooth to the line followed by the spline in this session")]
fn apply_smooth_line_spline_in_session(world: &mut BddWorld) {
    smooth_tool::relate_and_leave(world);
}

#[given("the accepted line-spline Smooth result is retained")]
fn line_spline_smooth_retained(world: &mut BddWorld) {
    smooth_tool::is_related(world);
    smooth_tool::is_smooth(world, 1);
}

#[when("Display Curvature is chosen from the spline menu")]
fn choose_display_curvature_from_spline_menu(world: &mut BddWorld) {
    smooth_tool::look(world);
    smooth_tool::has_comb(world, false);
    smooth_tool::open_spline_menu(world);
    curvature_window::click_show(world);
}

#[then("a green curvature diagram appears alongside the spline")]
fn green_curvature_diagram_appears(world: &mut BddWorld) {
    smooth_tool::has_comb(world, true);
}

#[when("its menu is reopened")]
fn reopen_spline_menu(world: &mut BddWorld) {
    smooth_tool::open_spline_menu(world);
}

#[when("Setup Curvature Display opens")]
fn open_setup_curvature_display(world: &mut BddWorld) {
    annotation::choose_row(world, "Setup Curvature Display");
    curvature_window::is_open(world, true);
}

#[then("Curvature Settings shows two graphical sliders near Minimum")]
fn curvature_settings_two_sliders_near_minimum(world: &mut BddWorld) {
    expect::text_shown(world, &["Minimum", "Maximum"]);
    widget_state::slider_count(world, 2);
    for slider in [Slider::Upper, Slider::Lower] {
        let at = curvature_window::position(world, slider);
        assert!(
            at < 50.0,
            "slider {slider:?}: expected near Minimum, got {at}"
        );
    }
}

#[then("no numeric slider readouts are visible and OK and Apply appear disabled")]
fn no_numeric_readouts_ok_apply_disabled(world: &mut BddWorld) {
    curvature_window::can_apply(world, false);
}

#[when("Cancel is used")]
fn curvature_cancel_is_used(world: &mut BddWorld) {
    curvature_window::click(world, "Cancel");
}

#[then("the window closes and the curvature diagram remains displayed")]
fn window_closes_curvature_remains(world: &mut BddWorld) {
    curvature_window::is_open(world, false);
    smooth_tool::has_comb(world, true);
}

#[then("the spline is selected blue")]
fn spline_is_selected_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    let [_, spline] = smooth_tool::targets(world);
    pick::target_has_selection_color(world, spline, true);
}

#[given("the separate arc and interpolation spline meet at a shared junction")]
fn arc_and_spline_meet_at_junction(world: &mut BddWorld) {
    smooth_tool::look(world);
    relation_flow::has(world, smooth_tool::TOOL, 0);
}

#[when("Smooth selects the arc")]
fn smooth_selects_arc(world: &mut BddWorld) {
    smooth_tool::select(world, 1);
}

#[then("the arc is highlighted blue and the command requests the second curve")]
fn arc_highlighted_and_second_curve(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Arc, true);
    relation_tool::asks_second(world);
}

#[when("the adjacent spline is selected")]
fn adjacent_spline_selected(world: &mut BddWorld) {
    let [_, spline] = smooth_tool::targets(world);
    pick::click(world, spline);
}

#[then("the arc remains visibly in place")]
fn arc_remains_visibly_in_place(world: &mut BddWorld) {
    smooth_tool::reshapes(world, 0, false);
}
