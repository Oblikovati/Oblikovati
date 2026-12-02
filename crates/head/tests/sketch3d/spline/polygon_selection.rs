// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for 3D Sketch Spline control-vertex, control-polygon, and endpoint chooser scenarios.
use super::helpers::*;
use super::*;
use crate::native::gui_loop_tests::application_bdd::sketch::spline_control_vertex::shared_2d;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialSketchAction};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates and enters an empty 3D sketch")]
fn create_and_enter_empty_3d_sketch(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    assert!(active_spatial_sketch(world).splines().is_empty());
}

#[given("the user creates a Control Vertex Spline with four distinct control vertices and exits the command")]
#[given("the user creates a Control Vertex Spline with four distinct vertices and exits the command")]
fn create_cv_spline_four_vertices(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::create_cv_spline_four_2d(world);
    }
    create_four_point_cv_spline(world);
    assert!(!spatial_state(world).spline.active);
}

#[given("the user creates and edits a 3D sketch with a control-vertex spline of four control points")]
fn create_and_edit_3d_sketch_with_cv_spline(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_four_point_cv_spline(world);
}

#[given("Polygon Visibility is enabled for the spline")]
#[given("its control polygon is visible and no command is active")]
#[given("the spline's control polygon is visible and no command is active")]
#[given("its dotted control polygon is visible and no sketch command is active")]
#[given("the dotted control polygon is visible and no sketch command is active")]
#[given("the spline's control polygon is visible and no sketch command is active")]
fn polygon_visible_and_idle(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::polygon_visible_idle_2d(world);
    }
    let sk = active_spatial_sketch(world);
    assert!(sk.splines()[0].polygon_visible);
    assert!(!spatial_state(world).spline.active);
}

#[given("an interior control vertex is visibly separated from the spline curve")]
fn interior_vertex_separated_from_curve(world: &mut ApplicationWorld) {
    let c_pt = spline_body_midpoint(world);
    let px_v = project(world, CV_P1);
    let px_c = project(world, c_pt);
    assert!((px_v[0] - px_c[0]).abs() + (px_v[1] - px_c[1]).abs() > 15);
}

#[given("the control polygon is visible with one segment separated in the viewport from the spline curve")]
#[given("an interior polygon segment is separated in the viewport from the spline curve and its vertices")]
fn polygon_segment_separated(world: &mut ApplicationWorld) {
    let s_pt = interior_polygon_segment_midpoint(world);
    let c_pt = spline_body_midpoint(world);
    let px_s = project(world, s_pt);
    let px_c = project(world, c_pt);
    assert!((px_s[0] - px_c[0]).abs() + (px_s[1] - px_c[1]).abs() > 12);
}

#[given("the spline curve is selected and no context menu is open")]
fn spline_curve_selected_no_menu(world: &mut ApplicationWorld) {
    let mid = spline_body_midpoint(world);
    click_model(world, mid);
    assert!(spatial_state(world).selected_spline.is_some());
}

#[given("an interior control vertex is selected and no context menu is open")]
fn interior_vertex_selected_no_menu(world: &mut ApplicationWorld) {
    click_model(world, CV_P1);
    assert!(spatial_state(world).selected_point.is_some());
}

#[when("the user clicks an interior control vertex away from the spline curve")]
#[when("the user clicks an interior control vertex away from the curve without a modifier")]
fn click_interior_control_vertex(world: &mut ApplicationWorld) {
    click_model(world, CV_P1);
}

#[then("the chosen control vertex is shown in the selection color")]
fn chosen_vertex_in_selection_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_some());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| a.selected && is_blue(&a.color)));
}

#[then("the spline curve remains in its unselected color")]
fn spline_curve_remains_unselected(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::spline_unselected_2d(world);
    }
    assert!(spatial_state(world).selected_spline.is_none());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| !a.selected && is_purple(&a.color)));
}

#[then("the dotted control polygon remains visible")]
#[then("the control polygon remains visible")]
fn dotted_polygon_remains_visible(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::polygon_remains_visible_2d(world);
    }
    assert!(active_spatial_sketch(world).splines()[0].polygon_visible);
    assert!(overlay_has_polygon_segments(world));
}

#[then("the context menu offers Polygon Visibility and Repeat Control Vertex Spline")]
fn context_offers_poly_vis_and_repeat(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
    world.expect_text("Repeat Control Vertex Spline");
}

#[then("the context menu does not offer Convert to Interpolation or Insert Vertex")]
fn context_omits_curve_actions(world: &mut ApplicationWorld) {
    assert!(!world.shows("Convert to Interpolation"));
    assert!(!world.shows("Insert Vertex"));
}

#[when("the user selects the interior control vertex and chooses Polygon Visibility from its context menu")]
fn select_interior_vertex_and_toggle_polygon_visibility(world: &mut ApplicationWorld) {
    click_model(world, CV_P1);
    assert!(spatial_state(world).selected_point.is_some());
    right_click_model(world, [4.5, -2.5, 0.0]);
    click_menu_item(world, "PolygonVisibility");
}

#[then("the dotted control polygon and its interior vertices are hidden")]
#[then("the dotted polygon and interior control vertices are hidden while the spline and its endpoints remain visible")]
#[then("the dotted polygon and interior control vertices disappear while the spline and its endpoints remain visible")]
fn polygon_and_interior_vertices_hidden(world: &mut ApplicationWorld) {
    assert!(!active_spatial_sketch(world).splines()[0].polygon_visible);
    assert!(!overlay_has_polygon_segments(world));
}

#[then("the spline curve and its endpoints remain visible")]
fn spline_curve_and_endpoints_visible(world: &mut ApplicationWorld) {
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| is_purple(&a.color)));
}

#[when("the user clicks the former interior vertex location")]
fn click_former_interior_vertex_location(world: &mut ApplicationWorld) {
    click_model(world, CV_P1);
}

#[then("the empty-space marking menu appears with Line and Finish 3D Sketch")]
#[then("the generic sketch marking menu offers Line and Finish 3D Sketch")]
fn generic_marking_menu_offers_line_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Line");
    world.expect_text("Finish 3D Sketch");
}

#[then("no control vertex or spline curve is shown selected")]
fn no_vertex_or_spline_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_none() && st.selected_spline.is_none());
}

#[when("the user dismisses the menu and clicks the spline curve")]
#[when("the user dismisses the menu and clicks the spline curve away from its control points")]
#[when("the user dismisses the menu and selects the spline curve")]
fn dismiss_menu_and_click_spline_curve(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::dismiss_and_select_curve_2d(world);
    }
    press_key(world, ViewportPhysicalKey::Escape);
    let mid = spline_body_midpoint(world);
    click_model(world, mid);
}

#[then("the spline curve remains selected in blue")]
fn spline_curve_selected_in_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_spline.is_some());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| a.selected && is_blue(&a.color)));
}

#[then("the context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility")]
fn curve_context_offers_three_actions(world: &mut ApplicationWorld) {
    world.expect_text("Convert to Interpolation");
    world.expect_text("Insert Vertex");
    world.expect_text("Polygon Visibility");
}

#[then("Polygon Visibility is unchecked")]
#[then("Polygon Visibility is unchecked in the curve context menu")]
fn polygon_visibility_unchecked(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::polygon_visibility_unchecked_2d(world);
    }
    assert!(!spatial_state(world).selected_spline_polygon_visible);
    world.expect_text("Polygon Visibility");
}

#[when("the user chooses Polygon Visibility")]
fn choose_polygon_visibility(world: &mut ApplicationWorld) {
    click_menu_item(world, "PolygonVisibility");
}

#[then("the dotted polygon and interior vertices reappear")]
#[then("the dotted polygon and interior control vertices reappear")]
fn dotted_polygon_reappears(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::polygon_remains_visible_2d(world);
    }
    assert!(active_spatial_sketch(world).splines()[0].polygon_visible);
    assert!(overlay_has_polygon_segments(world));
}

#[when("the user clicks the same interior vertex and right-clicks empty viewport space")]
fn click_same_interior_vertex_and_right_click(world: &mut ApplicationWorld) {
    click_model(world, CV_P1);
    right_click_model(world, [4.5, -2.5, 0.0]);
}

#[then("the interior vertex is selected while the spline curve is unselected")]
fn interior_vertex_selected_spline_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some() && st.selected_spline.is_none());
}

#[when("the user clicks one spline endpoint and opens the selection chooser")]
#[when("the user clicks a spline endpoint and opens the selection chooser")]
#[when("the user clicks the same endpoint and reopens the selection chooser")]
#[when("the user clicks the same endpoint and opens the selection chooser")]
fn click_endpoint_and_open_chooser(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::click_endpoint_open_chooser_2d(world);
    }
    click_model(world, CV_P0);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(CV_P0));
}

#[then("the chooser lists a Point followed by two Curve candidates for the active sketch")]
#[then("the chooser lists a Point and two Curve candidates for the active sketch")]
fn chooser_lists_point_and_two_curves(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::chooser_lists_point_two_curves_2d(world);
    }
    let cands = spatial_state(world).candidates;
    assert_eq!(cands.len(), 3, "expected 3 candidates, saw {cands:?}");
    assert_eq!(cands[0].kind, GuiSpatialCandidateKind::Point);
    assert_eq!(cands[1].kind, GuiSpatialCandidateKind::Curve);
    assert_eq!(cands[2].kind, GuiSpatialCandidateKind::Curve);
}

#[then("the chooser lists a Point and one Curve candidate for the active sketch")]
fn chooser_lists_point_and_one_curve(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::chooser_lists_point_one_curve_2d(world);
    }
    let cands = spatial_state(world).candidates;
    assert_eq!(cands.len(), 2, "expected 2 candidates, saw {cands:?}");
    assert_eq!(cands[0].kind, GuiSpatialCandidateKind::Point);
    assert_eq!(cands[1].kind, GuiSpatialCandidateKind::Curve);
}

#[then("the chooser closes and the endpoint is selected in blue while the spline curve remains unselected")]
fn chooser_closed_endpoint_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.candidates.is_empty());
    assert!(st.selected_point.is_some() && st.selected_spline.is_none());
}

#[when("the user chooses the first Curve candidate")]
#[when("the user chooses that Curve candidate")]
fn choose_first_curve_candidate(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::choose_first_curve_2d(world);
    }
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(1));
}

#[then("the chooser closes and the entire spline curve is selected in blue")]
#[then("the complete spline is selected in blue")]
fn chooser_closed_spline_selected(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::complete_spline_selected_2d(world);
    }
    let st = spatial_state(world);
    assert!(st.candidates.is_empty());
    assert!(st.selected_spline.is_some());
}

#[when("the user chooses the second Curve candidate")]
fn choose_second_curve_candidate(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::choose_second_curve_2d(world);
    }
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(2));
}

#[when("the user chooses the second Curve candidate and turns off Polygon Visibility from its context menu")]
fn choose_second_curve_and_hide_polygon(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(2));
    assert!(spatial_state(world).spline.selected_polygon_segment.is_some());
    right_click_model(world, [4.5, -2.5, 0.0]);
    click_menu_item(world, "PolygonVisibility");
}

#[then("the context menu offers Insert Vertex and shows Polygon Visibility checked")]
fn context_offers_insert_vertex_and_checked_poly(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::context_offers_insert_and_poly_2d(world);
    }
    world.expect_text("Insert Vertex");
    world.expect_text("Polygon Visibility");
    assert!(active_spatial_sketch(world).splines()[0].polygon_visible);
}

#[when("the user clicks that polygon segment away from its vertices and right-clicks empty viewport space")]
fn click_polygon_segment_and_right_click(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::click_polygon_segment_and_right_click_2d(world);
    }
    let seg_mid = interior_polygon_segment_midpoint(world);
    click_model(world, seg_mid);
    assert!(spatial_state(world).spline.selected_polygon_segment.is_some());
    right_click_model(world, [4.5, -2.5, 0.0]);
}

#[then("the marking menu shows Construction checked and offers Finish 3D Sketch")]
fn marking_shows_construction_checked_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Finish 3D Sketch");
}

#[then("a nearby pick cue identifies a Point in the active 3D sketch")]
fn pick_cue_identifies_point(world: &mut ApplicationWorld) {
    let cue = spatial_state(world)
        .pick_cue
        .expect("expected pick cue for control vertex");
    assert!(cue.contains("Point"), "expected Point cue, got {cue:?}");
}

#[then("the control vertex is blue and the spline curve remains in its unselected color")]
#[then("the control vertex is blue and the spline curve returns to its unselected color")]
#[then("the control vertex remains blue and the curve returns to its unselected color")]
fn vertex_blue_spline_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some() && st.selected_spline.is_none());
    assert!(st.spline.hovered_spline.is_none());
}

#[then("the context list shows Polygon Visibility checked")]
fn context_list_shows_poly_checked(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
    assert!(active_spatial_sketch(world).splines()[0].polygon_visible);
}

#[then("the spline curve is blue and the control vertex is no longer blue")]
fn spline_blue_vertex_not_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_spline.is_some() && st.selected_point.is_none());
}

#[then("the context list offers Convert to Interpolation, Insert Vertex, and checked Polygon Visibility")]
fn context_list_offers_curve_actions_checked(world: &mut ApplicationWorld) {
    world.expect_text("Convert to Interpolation");
    world.expect_text("Insert Vertex");
    world.expect_text("Polygon Visibility");
    assert!(spatial_state(world).selected_spline_polygon_visible);
}

#[when("the user right-clicks the spline curve away from its control vertices")]
fn right_click_spline_curve_away_from_vertices(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return shared_2d::right_click_spline_curve_away_2d(world);
    }
    let mid = spline_body_midpoint(world);
    right_click_model(world, mid);
}

#[then("the control vertex remains blue and the curve appears green under the pointer")]
fn vertex_remains_blue_curve_green(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some() && st.selected_spline.is_none());
    assert!(st.spline.hovered_spline.is_some());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| is_green(&a.color)));
}

#[when("the user right-clicks an interior control vertex away from the curve")]
fn right_click_interior_vertex_away_from_curve(world: &mut ApplicationWorld) {
    right_click_model(world, CV_P1);
}

#[then("the spline curve remains blue")]
fn spline_curve_remains_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_spline.is_some());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| a.selected && is_blue(&a.color)));
}

#[when("the user selects that segment and chooses Polygon Visibility from its context menu")]
fn select_segment_and_toggle_polygon_visibility(world: &mut ApplicationWorld) {
    let seg_mid = interior_polygon_segment_midpoint(world);
    click_model(world, seg_mid);
    assert!(spatial_state(world).spline.selected_polygon_segment.is_some());
    right_click_model(world, [4.5, -2.5, 0.0]);
    click_menu_item(world, "PolygonVisibility");
}

#[when("the user clicks the former segment location and right-clicks empty viewport space")]
fn click_former_segment_and_right_click(world: &mut ApplicationWorld) {
    let seg_mid = interior_polygon_segment_midpoint(world);
    click_model(world, seg_mid);
    right_click_model(world, [4.5, -2.5, 0.0]);
}
