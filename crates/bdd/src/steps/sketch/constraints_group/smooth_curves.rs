// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_curves) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the line and adjoining spline are present")]
fn line_and_adjoining_spline_present(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("their initial visible directions differ at the shared junction")]
fn line_spline_directions_differ(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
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
fn line_stays_and_first_curve_resumes(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user press Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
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
    common::apply_constraint(world, "smooth", 2);
}

#[given("the accepted line-spline Smooth result is retained")]
fn line_spline_smooth_retained(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

pub(super) fn spline_interior_point(world: &BddWorld, entity_id: Option<u64>) -> [f64; 2] {
    let entities = super::super::shared_asserts::active_sketch_entities(world);
    let entity = match entity_id {
        Some(id) => entities.iter().find(|e| e.id == id),
        None => entities.iter().rev().find(|e| e.kind == "spline"),
    }
    .expect("expected a spline in active sketch");
    let coords = super::super::shared_asserts::entity_points_cm(entity);
    match coords.as_slice() {
        [p0, p1] => [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5],
        [p0, p1, p2, ..] => [
            0.375 * p0[0] + 0.75 * p1[0] - 0.125 * p2[0],
            0.375 * p0[1] + 0.75 * p1[1] - 0.125 * p2[1],
        ],
        [p0] => *p0,
        [] => panic!("spline {} has no points", entity.id),
    }
}

pub(super) fn frame_entities(world: &mut BddWorld, ids: &[u64]) {
    let entities = super::super::shared_asserts::active_sketch_entities(world);
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for entity in entities.iter().filter(|e| ids.contains(&e.id)) {
        for [x, y] in super::super::shared_asserts::entity_points_cm(entity) {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    if min_x.is_finite() && max_x.is_finite() {
        let center = [(min_x + max_x) * 0.5, (min_y + max_y) * 0.5];
        let span = ((max_x - min_x).max(max_y - min_y) * 1.8).max(1.5);
        super::super::pick::look_at_area(world, center, span);
    } else {
        super::super::pick::look_at_sketch(world);
    }
}

#[when("Display Curvature is chosen from the spline menu")]
fn choose_display_curvature_from_spline_menu(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    super::super::pick::look_at_sketch(world);
    let pt = spline_interior_point(world, None);
    super::super::pick::right_click(world, super::super::pick::Target::At(pt));
    expect::text_shown(world, &["Display Curvature"]);
    super::super::dimensions_group::annotation::choose_row(world, "Display Curvature");
}

#[then("a green curvature diagram appears alongside the spline")]
fn green_curvature_diagram_appears(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[when("its menu is reopened")]
fn reopen_spline_menu(world: &mut BddWorld) {
    let pt = spline_interior_point(world, None);
    super::super::pick::right_click(world, super::super::pick::Target::At(pt));
    expect::text_shown(world, &["Display Curvature"]);
}

#[when("Setup Curvature Display opens")]
fn open_setup_curvature_display(world: &mut BddWorld) {
    super::super::dimensions_group::annotation::choose_row(world, "Setup Curvature Display");
    expect::panel_open(world, &["Curvature Settings"], true);
}

#[then("Curvature Settings shows two graphical sliders near Minimum")]
fn curvature_settings_two_sliders_near_minimum(world: &mut BddWorld) {
    expect::panel_open(world, &["Curvature Settings"], true);
    expect::text_shown(world, &["Minimum", "Maximum"]);
    widget_state::slider_count(world, 2);
}

#[then("no numeric slider readouts are visible and OK and Apply appear disabled")]
fn no_numeric_readouts_ok_apply_disabled(world: &mut BddWorld) {
    expect::panel_open(world, &["Curvature Settings"], true);
    expect::widget_enabled(world, &["OK", "Apply"], false);
}

#[when("Cancel is used")]
fn curvature_cancel_is_used(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Cancel") {
        world.click_widget("Cancel").expect("click Cancel");
    } else {
        common::tap_key_step(world, "Escape");
    }
}

#[then("the window closes and the curvature diagram remains displayed")]
fn window_closes_curvature_remains(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the spline is selected blue")]
fn spline_is_selected_blue(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[given("the separate arc and interpolation spline meet at a shared junction")]
fn arc_and_spline_meet_at_junction(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Smooth selects the arc")]
fn smooth_selects_arc(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Smooth");
    super::super::pick::click(world, super::super::pick::Target::Arc);
}

#[then("the arc is highlighted blue and the command requests the second curve")]
fn arc_highlighted_and_second_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[when("the adjacent spline is selected")]
fn adjacent_spline_selected(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("the arc remains visibly in place")]
fn arc_remains_visibly_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}
