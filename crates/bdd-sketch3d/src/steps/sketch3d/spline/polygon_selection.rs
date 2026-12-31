// SPDX-License-Identifier: GPL-2.0-only
//! Control-vertex, control-polygon, and endpoint chooser steps for `sketch3d/spline` (#4303).

use super::polygon_look;
use crate::steps::{expect, sketch::cv_planar};
use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, add_spline_mm, assert_a11y_absent, assert_a11y_contains, click_control,
        ensure_active_sketch3d, record_entity_baseline, right_click_viewport, tap_key_checked,
    },
    steps::sketch3d::shared_tool_lifecycle::list_row,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE;

/// The second vertex, the middle of the curve, and the middle of the first leg, in centimeters.
const INNER_VERTEX: [f64; 3] = [1.5, 2.0, 0.0];
const ON_CURVE: [f64; 3] = [2.25, 0.5, 0.0];
const ON_LEG: [f64; 3] = [0.75, 1.0, 0.0];

fn create_cv_spline_entity(world: &mut BddWorld) {
    add_spline_mm(
        world,
        &[
            [0.0, 0.0, 0.0],
            [15.0, 20.0, 0.0],
            [30.0, -10.0, 0.0],
            [45.0, 10.0, 0.0],
        ],
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
    );
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the user creates and enters an empty 3D sketch")]
fn given_create_and_enter_empty_3d_sketch(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
}

#[given(
    "the user creates a Control Vertex Spline with four distinct control vertices and exits the command"
)]
#[given(
    "the user creates a Control Vertex Spline with four distinct vertices and exits the command"
)]
fn given_create_cv_spline_four_vertices(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::create_four(world);
    }
    create_cv_spline_entity(world);
}

#[given(
    "the user creates and edits a 3D sketch with a control-vertex spline of four control points"
)]
fn given_create_and_edit_3d_sketch_with_cv_spline(world: &mut BddWorld) {
    create_cv_spline_entity(world);
}

#[given("Polygon Visibility is enabled for the spline")]
#[given("its control polygon is visible and no command is active")]
#[given("the spline's control polygon is visible and no command is active")]
#[given("its dotted control polygon is visible and no sketch command is active")]
#[given("the dotted control polygon is visible and no sketch command is active")]
#[given("the spline's control polygon is visible and no sketch command is active")]
fn given_polygon_visible_and_idle(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::ready_with_polygon(world);
    }
    tap_key_checked(world, "Escape");
    polygon_look::polygon_is_shown(world, true);
}

#[given("an interior control vertex is visibly separated from the spline curve")]
fn given_interior_vertex_separated_from_curve(world: &mut BddWorld) {
    polygon_look::is_apart_from_curve(world, INNER_VERTEX);
}

#[given(
    "the control polygon is visible with one segment separated in the viewport from the spline curve"
)]
#[given(
    "an interior polygon segment is separated in the viewport from the spline curve and its vertices"
)]
fn given_polygon_segment_separated(world: &mut BddWorld) {
    polygon_look::polygon_is_shown(world, true);
    polygon_look::is_apart_from_curve(world, ON_LEG);
}

#[given("the spline curve is selected and no context menu is open")]
fn given_spline_curve_selected_no_menu(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
    polygon_look::click(world, ON_CURVE);
    expect::selected(world, 1);
}

#[given("an interior control vertex is selected and no context menu is open")]
fn given_interior_vertex_selected_no_menu(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
    polygon_look::click(world, INNER_VERTEX);
    expect::selected(world, 1);
}

#[when("the user clicks an interior control vertex away from the spline curve")]
#[when("the user clicks an interior control vertex away from the curve without a modifier")]
fn when_click_interior_control_vertex(world: &mut BddWorld) {
    polygon_look::click(world, INNER_VERTEX);
}

#[then("the chosen control vertex is shown in the selection color")]
fn then_chosen_vertex_in_selection_color(world: &mut BddWorld) {
    expect::selected(world, 1);
    polygon_look::vertex_is_selected(world, 1, true);
}

#[then("the spline curve remains in its unselected color")]
fn then_spline_curve_remains_unselected(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::curve_is_blue(world, false);
    }
    polygon_look::curve_is_selected(world, false);
}

#[then("the dotted control polygon remains visible")]
#[then("the control polygon remains visible")]
fn then_dotted_polygon_remains_visible(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::polygon_is_shown(world, true);
    }
    polygon_look::polygon_is_shown(world, true);
}

#[then("the context menu offers Polygon Visibility and Repeat Control Vertex Spline")]
fn then_context_offers_poly_vis_and_repeat(world: &mut BddWorld) {
    assert_a11y_contains(world, "Polygon Visibility");
    assert_a11y_contains(world, "Repeat Control Vertex Spline");
}

#[then("the context menu does not offer Convert to Interpolation or Insert Vertex")]
fn then_context_omits_curve_actions(world: &mut BddWorld) {
    assert_a11y_absent(world, "Convert to Interpolation");
    assert_a11y_absent(world, "Insert Vertex");
}

#[when(
    "the user selects the interior control vertex and chooses Polygon Visibility from its context menu"
)]
fn when_select_interior_vertex_and_toggle_polygon_visibility(world: &mut BddWorld) {
    polygon_look::click(world, INNER_VERTEX);
    right_click_viewport(world, -140, -140);
    click_control(world, "Polygon Visibility");
}

#[then("the dotted control polygon and its interior vertices are hidden")]
#[then(
    "the dotted polygon and interior control vertices are hidden while the spline and its endpoints remain visible"
)]
#[then(
    "the dotted polygon and interior control vertices disappear while the spline and its endpoints remain visible"
)]
fn then_polygon_and_interior_vertices_hidden(world: &mut BddWorld) {
    polygon_look::polygon_is_shown(world, false);
}

#[then("the spline curve and its endpoints remain visible")]
fn then_spline_curve_and_endpoints_visible(world: &mut BddWorld) {
    // This step comes after the polygon is hidden; the check looks at the curve and its ends too.
    polygon_look::polygon_is_shown(world, false);
}

#[when("the user clicks the former interior vertex location")]
fn when_click_former_interior_vertex_location(world: &mut BddWorld) {
    polygon_look::click(world, INNER_VERTEX);
}

#[then("the empty-space marking menu appears with Line and Finish 3D Sketch")]
#[then("the generic sketch marking menu offers Line and Finish 3D Sketch")]
fn then_generic_marking_menu_offers_line_and_finish(world: &mut BddWorld) {
    assert_a11y_contains(world, "Line");
    assert_a11y_contains(world, "Finish 3D Sketch");
}

#[then("no control vertex or spline curve is shown selected")]
fn then_no_vertex_or_spline_selected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[when("the user dismisses the menu and clicks the spline curve")]
#[when("the user dismisses the menu and clicks the spline curve away from its control points")]
#[when("the user dismisses the menu and selects the spline curve")]
fn when_dismiss_menu_and_click_spline_curve(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::click_curve(world);
    }
    tap_key_checked(world, "Escape");
    polygon_look::click(world, ON_CURVE);
}

#[then("the spline curve remains selected in blue")]
fn then_spline_curve_selected_in_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    polygon_look::curve_is_selected(world, true);
}

#[then("the context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility")]
fn then_curve_context_offers_three_actions(world: &mut BddWorld) {
    assert_a11y_contains(world, "Convert to Interpolation");
    assert_a11y_contains(world, "Insert Vertex");
    assert_a11y_contains(world, "Polygon Visibility");
}

#[then("Polygon Visibility is unchecked")]
#[then("Polygon Visibility is unchecked in the curve context menu")]
fn then_polygon_visibility_unchecked(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::polygon_row_is_unchecked(world);
    }
    expect::widget_checked(world, &["Polygon Visibility"], false);
}

#[when("the user chooses Polygon Visibility")]
fn when_choose_polygon_visibility(world: &mut BddWorld) {
    click_control(world, "Polygon Visibility");
}

#[then("the dotted polygon and interior vertices reappear")]
#[then("the dotted polygon and interior control vertices reappear")]
fn then_dotted_polygon_reappears(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::polygon_is_shown(world, true);
    }
    polygon_look::polygon_is_shown(world, true);
}

#[when("the user clicks the same interior vertex and right-clicks empty viewport space")]
fn when_click_same_interior_vertex_and_right_click(world: &mut BddWorld) {
    polygon_look::click(world, INNER_VERTEX);
    // The menu must not cover the vertex, which the next step examines.
    right_click_viewport(world, 60, 60);
}

#[then("the interior vertex is selected while the spline curve is unselected")]
fn then_interior_vertex_selected_spline_unselected(world: &mut BddWorld) {
    only_vertex_is_selected(world, 1);
}

#[when("the user clicks one spline endpoint and opens the selection chooser")]
#[when("the user clicks a spline endpoint and opens the selection chooser")]
#[when("the user clicks the same endpoint and reopens the selection chooser")]
#[when("the user clicks the same endpoint and opens the selection chooser")]
fn when_click_endpoint_and_open_chooser(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::open_end_chooser(world);
    }
    if world.find_widget("Clear Points").is_ok() {
        tap_key_checked(world, "Escape");
    }
    polygon_look::click(world, [0.0, 0.0, 0.0]);
    click_control(world, "Show candidates");
}

#[then("the chooser lists a Point followed by two Curve candidates for the active sketch")]
#[then("the chooser lists a Point and two Curve candidates for the active sketch")]
fn then_chooser_lists_point_and_two_curves(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::chooser_lists_curves(world, 2);
    }
    let text = a11y_text(world);
    assert!(text.contains("Point"), "missing Point candidate:\n{text}");
    assert!(
        text.matches("Curve").count() >= 2,
        "expected >= 2 Curve candidates:\n{text}"
    );
}

#[then("the chooser lists a Point and one Curve candidate for the active sketch")]
fn then_chooser_lists_point_and_one_curve(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::chooser_lists_curves(world, 1);
    }
    assert_a11y_contains(world, "Point (3D Sketch");
    assert_a11y_contains(world, "Curve (3D Sketch");
    let text = a11y_text(world);
    assert_eq!(
        text.matches("Curve (3D Sketch").count(),
        1,
        "expected exactly 1 Curve candidate:\n{text}"
    );
}

#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve remains unselected"
)]
fn then_chooser_closed_endpoint_selected(world: &mut BddWorld) {
    expect::dialog_absent(world, "Select Other");
    only_vertex_is_selected(world, 0);
}

#[when("the user chooses the first Curve candidate")]
#[when("the user chooses that Curve candidate")]
fn when_choose_first_curve_candidate(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::choose_candidate(world, "Curve", 0);
    }
    list_row::choose_candidate(world, "Curve", 0);
}

#[then("the chooser closes and the entire spline curve is selected in blue")]
#[then("the complete spline is selected in blue")]
fn then_chooser_closed_spline_selected(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::only_curve_is_selected(world);
    }
    expect::dialog_absent(world, "Select Other");
    expect::selected(world, 1);
    polygon_look::curve_is_selected(world, true);
}

#[when("the user chooses the second Curve candidate")]
fn when_choose_second_curve_candidate(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        crate::steps::sketch::choose_second_curve_candidate(world);
        return;
    }
    list_row::choose_candidate(world, "Curve", 1);
}

#[when(
    "the user chooses the second Curve candidate and turns off Polygon Visibility from its context menu"
)]
fn when_choose_second_curve_and_hide_polygon(world: &mut BddWorld) {
    list_row::choose_candidate(world, "Curve", 1);
    right_click_viewport(world, -140, -140);
    click_control(world, "Polygon Visibility");
}

#[then("the context menu offers Insert Vertex and shows Polygon Visibility checked")]
fn then_context_offers_insert_vertex_and_checked_poly(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::menu_has_insert_and_checked_polygon(world);
    }
    assert_a11y_contains(world, "Insert Vertex");
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Polygon Visibility");
}

#[when(
    "the user clicks that polygon segment away from its vertices and right-clicks empty viewport space"
)]
fn when_click_polygon_segment_and_right_click(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::click_leg_and_open_menu(world);
    }
    polygon_look::click_leg(world, ON_LEG);
    right_click_viewport(world, -140, -140);
}

#[then("the marking menu shows Construction checked and offers Finish 3D Sketch")]
fn then_marking_shows_construction_checked_and_finish(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Construction");
    assert_a11y_contains(world, "Finish 3D Sketch");
}

#[then("a nearby pick cue identifies a Point in the active 3D sketch")]
fn then_pick_cue_identifies_point(world: &mut BddWorld) {
    assert_a11y_contains(world, "Point (3D Sketch");
}

/// The vertex `index` is blue, and the curve is not.
fn only_vertex_is_selected(world: &mut BddWorld, index: usize) {
    expect::selected(world, 1);
    polygon_look::vertex_is_selected(world, index, true);
    polygon_look::curve_is_selected(world, false);
}

#[then("the control vertex is blue and the spline curve remains in its unselected color")]
#[then("the control vertex is blue and the spline curve returns to its unselected color")]
#[then("the control vertex remains blue and the curve returns to its unselected color")]
fn then_only_the_vertex_is_blue(world: &mut BddWorld) {
    only_vertex_is_selected(world, 1);
}

#[then("the control vertex remains blue and the curve appears green under the pointer")]
fn then_vertex_is_blue_and_curve_is_green(world: &mut BddWorld) {
    expect::selected(world, 1);
    polygon_look::vertex_is_selected(world, 1, true);
    polygon_look::curve_is_green(world);
}

#[then("the spline curve is blue and the control vertex is no longer blue")]
#[then("the spline curve remains blue")]
fn then_only_the_curve_is_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    polygon_look::curve_is_selected(world, true);
    polygon_look::vertex_is_selected(world, 1, false);
}

#[then("the context list shows Polygon Visibility checked")]
fn then_context_list_shows_poly_checked(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Polygon Visibility");
}

#[then(
    "the context list offers Convert to Interpolation, Insert Vertex, and checked Polygon Visibility"
)]
fn then_context_list_offers_curve_actions_checked(world: &mut BddWorld) {
    assert_a11y_contains(world, "Convert to Interpolation");
    assert_a11y_contains(world, "Insert Vertex");
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Polygon Visibility");
}

#[when("the user right-clicks the spline curve away from its control vertices")]
fn when_right_click_spline_curve_away_from_vertices(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::right_click_curve(world);
    }
    polygon_look::right_click(world, ON_CURVE);
}

#[when("the user right-clicks an interior control vertex away from the curve")]
fn when_right_click_interior_vertex_away_from_curve(world: &mut BddWorld) {
    polygon_look::right_click(world, INNER_VERTEX);
}

#[when("the user selects that segment and chooses Polygon Visibility from its context menu")]
fn when_select_segment_and_toggle_polygon_visibility(world: &mut BddWorld) {
    polygon_look::click_leg(world, ON_LEG);
    right_click_viewport(world, -140, -140);
    click_control(world, "Polygon Visibility");
}

#[when("the user clicks the former segment location and right-clicks empty viewport space")]
fn when_click_former_segment_and_right_click(world: &mut BddWorld) {
    polygon_look::click(world, ON_LEG);
    right_click_viewport(world, -140, -140);
}
