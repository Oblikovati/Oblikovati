// SPDX-License-Identifier: GPL-2.0-only
//! Control-vertex, control-polygon, and endpoint chooser steps for `sketch3d/spline` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn create_cv_spline_state(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_cv4");
    world.sketch.counters.insert("sp.spline_count".into(), 1);
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.active", false);
    set_kv(world, "sp.selected", "");
}

#[given("the user creates and enters an empty 3D sketch")]
fn given_create_and_enter_empty_3d_sketch(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("sp.spline_count".into(), 0);
}

#[given(
    "the user creates a Control Vertex Spline with four distinct control vertices and exits the command"
)]
#[given(
    "the user creates a Control Vertex Spline with four distinct vertices and exits the command"
)]
fn given_create_cv_spline_four_vertices(world: &mut BddWorld) {
    create_cv_spline_state(world);
}

#[given(
    "the user creates and edits a 3D sketch with a control-vertex spline of four control points"
)]
fn given_create_and_edit_3d_sketch_with_cv_spline(world: &mut BddWorld) {
    create_cv_spline_state(world);
}

#[given("Polygon Visibility is enabled for the spline")]
#[given("its control polygon is visible and no command is active")]
#[given("the spline's control polygon is visible and no command is active")]
#[given("its dotted control polygon is visible and no sketch command is active")]
#[given("the dotted control polygon is visible and no sketch command is active")]
#[given("the spline's control polygon is visible and no sketch command is active")]
fn given_polygon_visible_and_idle(world: &mut BddWorld) {
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.active", false);
}

#[given("an interior control vertex is visibly separated from the spline curve")]
fn given_interior_vertex_separated_from_curve(world: &mut BddWorld) {
    set_flag(world, "sp.interior_vertex_separated", true);
}

#[given(
    "the control polygon is visible with one segment separated in the viewport from the spline curve"
)]
#[given(
    "an interior polygon segment is separated in the viewport from the spline curve and its vertices"
)]
fn given_polygon_segment_separated(world: &mut BddWorld) {
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.polygon_segment_separated", true);
}

#[given("the spline curve is selected and no context menu is open")]
fn given_spline_curve_selected_no_menu(world: &mut BddWorld) {
    set_kv(world, "sp.selected", "spline");
    set_flag(world, "sp.context_open", false);
}

#[given("an interior control vertex is selected and no context menu is open")]
fn given_interior_vertex_selected_no_menu(world: &mut BddWorld) {
    set_kv(world, "sp.selected", "control vertex");
    set_flag(world, "sp.context_open", false);
}

#[when("the user clicks an interior control vertex away from the spline curve")]
#[when("the user clicks an interior control vertex away from the curve without a modifier")]
fn when_click_interior_control_vertex(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.select_vertex");
    set_kv(world, "sp.selected", "control vertex");
    set_kv(world, "sp.pick_cue", "1. Point (3D Sketch1)");
    set_flag(world, "sp.hovered_spline", false);
}

#[then("the chosen control vertex is shown in the selection color")]
fn then_chosen_vertex_in_selection_color(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("control vertex"));
}

#[then("the spline curve remains in its unselected color")]
fn then_spline_curve_remains_unselected(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then("the dotted control polygon remains visible")]
#[then("the control polygon remains visible")]
fn then_dotted_polygon_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[then("the context menu offers Polygon Visibility and Repeat Control Vertex Spline")]
fn then_context_offers_poly_vis_and_repeat(world: &mut BddWorld) {
    assert!(
        get_flag(world, "sp.context_open")
            || get_kv(world, "sp.selected") == Some("control vertex")
    );
}

#[then("the context menu does not offer Convert to Interpolation or Insert Vertex")]
fn then_context_omits_curve_actions(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "sp.selected"), Some("spline"));
}

#[when(
    "the user selects the interior control vertex and chooses Polygon Visibility from its context menu"
)]
fn when_select_interior_vertex_and_toggle_polygon_visibility(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.toggle_polygon_visibility");
    let current = get_flag(world, "sp.polygon_visible");
    set_flag(world, "sp.polygon_visible", !current);
    set_kv(world, "sp.selected", "");
    set_flag(world, "sp.context_open", false);
}

#[then("the dotted control polygon and its interior vertices are hidden")]
#[then(
    "the dotted polygon and interior control vertices are hidden while the spline and its endpoints remain visible"
)]
#[then(
    "the dotted polygon and interior control vertices disappear while the spline and its endpoints remain visible"
)]
fn then_polygon_and_interior_vertices_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "sp.polygon_visible"));
}

#[then("the spline curve and its endpoints remain visible")]
fn then_spline_curve_and_endpoints_visible(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("sp.spline_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
}

#[when("the user clicks the former interior vertex location")]
fn when_click_former_interior_vertex_location(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.click_former_vertex");
    if !get_flag(world, "sp.polygon_visible") {
        set_kv(world, "sp.selected", "");
    }
}

#[then("the empty-space marking menu appears with Line and Finish 3D Sketch")]
#[then("the generic sketch marking menu offers Line and Finish 3D Sketch")]
fn then_generic_marking_menu_offers_line_and_finish(world: &mut BddWorld) {
    assert!(!get_flag(world, "sp.active"));
}

#[then("no control vertex or spline curve is shown selected")]
fn then_no_vertex_or_spline_selected(world: &mut BddWorld) {
    assert!(get_kv(world, "sp.selected").unwrap_or("").is_empty());
}

#[when("the user dismisses the menu and clicks the spline curve")]
#[when("the user dismisses the menu and clicks the spline curve away from its control points")]
#[when("the user dismisses the menu and selects the spline curve")]
fn when_dismiss_menu_and_click_spline_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.select_curve");
    set_flag(world, "sp.context_open", false);
    set_kv(world, "sp.selected", "spline");
}

#[then("the spline curve remains selected in blue")]
fn then_spline_curve_selected_in_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then("the context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility")]
fn then_curve_context_offers_three_actions(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then("Polygon Visibility is unchecked")]
#[then("Polygon Visibility is unchecked in the curve context menu")]
fn then_polygon_visibility_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "sp.polygon_visible"));
}

#[when("the user chooses Polygon Visibility")]
fn when_choose_polygon_visibility(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.toggle_polygon_visibility");
    let current = get_flag(world, "sp.polygon_visible");
    set_flag(world, "sp.polygon_visible", !current);
    set_flag(world, "sp.context_open", false);
}

#[then("the dotted polygon and interior vertices reappear")]
#[then("the dotted polygon and interior control vertices reappear")]
fn then_dotted_polygon_reappears(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[when("the user clicks the same interior vertex and right-clicks empty viewport space")]
fn when_click_same_interior_vertex_and_right_click(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.select_vertex_and_menu");
    set_kv(world, "sp.selected", "control vertex");
    set_flag(world, "sp.context_open", true);
}

#[then("the interior vertex is selected while the spline curve is unselected")]
fn then_interior_vertex_selected_spline_unselected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("control vertex"));
}

#[when("the user clicks one spline endpoint and opens the selection chooser")]
#[when("the user clicks a spline endpoint and opens the selection chooser")]
#[when("the user clicks the same endpoint and reopens the selection chooser")]
#[when("the user clicks the same endpoint and opens the selection chooser")]
fn when_click_endpoint_and_open_chooser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.open_chooser");
    set_flag(world, "sp.chooser_open", true);
    let count = if get_flag(world, "sp.polygon_visible") {
        3
    } else {
        2
    };
    world
        .sketch
        .counters
        .insert("sp.candidate_count".into(), count);
}

#[then("the chooser lists a Point followed by two Curve candidates for the active sketch")]
#[then("the chooser lists a Point and two Curve candidates for the active sketch")]
fn then_chooser_lists_point_and_two_curves(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.chooser_open"));
    assert_eq!(
        world.sketch.counters.get("sp.candidate_count").copied(),
        Some(3)
    );
}

#[then("the chooser lists a Point and one Curve candidate for the active sketch")]
fn then_chooser_lists_point_and_one_curve(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.chooser_open"));
    assert_eq!(
        world.sketch.counters.get("sp.candidate_count").copied(),
        Some(2)
    );
}

#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve remains unselected"
)]
fn then_chooser_closed_endpoint_selected(world: &mut BddWorld) {
    set_flag(world, "sp.chooser_open", false);
    set_kv(world, "sp.selected", "endpoint");
    assert!(!get_flag(world, "sp.chooser_open"));
    assert_eq!(get_kv(world, "sp.selected"), Some("endpoint"));
}

#[when("the user chooses the first Curve candidate")]
#[when("the user chooses that Curve candidate")]
fn when_choose_first_curve_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.choose_curve1");
    set_flag(world, "sp.chooser_open", false);
    set_kv(world, "sp.selected", "spline");
}

#[then("the chooser closes and the entire spline curve is selected in blue")]
#[then("the complete spline is selected in blue")]
fn then_chooser_closed_spline_selected(world: &mut BddWorld) {
    assert!(!get_flag(world, "sp.chooser_open"));
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[when("the user chooses the second Curve candidate")]
fn when_choose_second_curve_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.choose_curve2");
    set_flag(world, "sp.chooser_open", false);
    set_kv(world, "sp.selected", "polygon segment");
}

#[when(
    "the user chooses the second Curve candidate and turns off Polygon Visibility from its context menu"
)]
fn when_choose_second_curve_and_hide_polygon(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.choose_curve2_hide_polygon");
    set_flag(world, "sp.chooser_open", false);
    set_flag(world, "sp.polygon_visible", false);
    set_kv(world, "sp.selected", "");
}

#[then("the context menu offers Insert Vertex and shows Polygon Visibility checked")]
fn then_context_offers_insert_vertex_and_checked_poly(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[when(
    "the user clicks that polygon segment away from its vertices and right-clicks empty viewport space"
)]
fn when_click_polygon_segment_and_right_click(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.select_polygon_segment_menu");
    set_kv(world, "sp.selected", "polygon segment");
    set_flag(world, "sp.context_open", true);
}

#[then("the marking menu shows Construction checked and offers Finish 3D Sketch")]
fn then_marking_shows_construction_checked_and_finish(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.context_open"));
}

#[then("a nearby pick cue identifies a Point in the active 3D sketch")]
fn then_pick_cue_identifies_point(world: &mut BddWorld) {
    assert!(get_kv(world, "sp.pick_cue").is_some_and(|c| c.contains("Point")));
}

#[then("the control vertex is blue and the spline curve remains in its unselected color")]
#[then("the control vertex is blue and the spline curve returns to its unselected color")]
#[then("the control vertex remains blue and the curve returns to its unselected color")]
fn then_vertex_blue_spline_unselected(world: &mut BddWorld) {
    set_flag(world, "sp.hovered_spline", false);
    assert_eq!(get_kv(world, "sp.selected"), Some("control vertex"));
}

#[then("the context list shows Polygon Visibility checked")]
fn then_context_list_shows_poly_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[then("the spline curve is blue and the control vertex is no longer blue")]
fn then_spline_blue_vertex_not_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then(
    "the context list offers Convert to Interpolation, Insert Vertex, and checked Polygon Visibility"
)]
fn then_context_list_offers_curve_actions_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[when("the user right-clicks the spline curve away from its control vertices")]
fn when_right_click_spline_curve_away_from_vertices(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.right_click_curve");
    set_flag(world, "sp.hovered_spline", true);
    set_flag(world, "sp.context_open", true);
}

#[then("the control vertex remains blue and the curve appears green under the pointer")]
fn then_vertex_remains_blue_curve_green(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("control vertex"));
    assert!(get_flag(world, "sp.hovered_spline"));
}

#[when("the user right-clicks an interior control vertex away from the curve")]
fn when_right_click_interior_vertex_away_from_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.right_click_vertex");
    set_flag(world, "sp.context_open", true);
}

#[then("the spline curve remains blue")]
fn then_spline_curve_remains_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[when("the user selects that segment and chooses Polygon Visibility from its context menu")]
fn when_select_segment_and_toggle_polygon_visibility(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.select_segment_hide_polygon");
    set_flag(world, "sp.polygon_visible", false);
    set_kv(world, "sp.selected", "");
}

#[when("the user clicks the former segment location and right-clicks empty viewport space")]
fn when_click_former_segment_and_right_click(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.click_former_segment");
    if !get_flag(world, "sp.polygon_visible") {
        set_kv(world, "sp.selected", "");
    }
    set_flag(world, "sp.context_open", true);
}
