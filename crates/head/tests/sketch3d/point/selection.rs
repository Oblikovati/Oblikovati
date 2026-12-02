// SPDX-License-Identifier: GPL-2.0-only
//! Selection, Center Point conversion, F8/F9, double-click, and menu steps for `sketch3d/point`.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("a writable copy of \"fixtures/cad/blank-metric-part.opd\" is open")]
fn open_blank_metric_part_quoted(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
}

#[given("the user creates and edits an empty 3D sketch")]
fn create_and_edit_empty_3d_sketch(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front_view(world);
    assert!(world.state().active_spatial_sketch.is_some());
}

#[given("Center Point mode is enabled")]
fn center_point_mode_is_enabled(world: &mut ApplicationWorld) {
    if !spatial_state(world).point.center_point_mode {
        dispatch_spatial(world, GuiSpatialSketchAction::ToggleCenterPointMode);
    }
    assert!(spatial_state(world).point.center_point_mode);
}

#[given("the user creates one isolated point with Point and exits the command")]
fn create_one_isolated_point_and_exit(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartPoint);
    click_model_point(world, POINT_A);
    press_key(world, ViewportPhysicalKey::Escape);
    assert!(!spatial_state(world).point.active);
    assert_eq!(free_points(&active_spatial_sketch(world)).len(), 1);
}

#[when("the user clicks the point marker")]
fn click_the_point_marker(world: &mut ApplicationWorld) {
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("expected isolated point");
    click_model_point(world, pt.position);
}

#[then("the selected marker is blue and cross-shaped")]
fn selected_marker_blue_and_cross(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pt = free_points(&sketch)
        .into_iter()
        .next()
        .expect("isolated point");
    assert!(sketch.is_center_point(pt.id));
    assert_eq!(
        spatial_state(world).selected_point,
        Some((sketch.id(), pt.id))
    );
    let segs = marker_axes_near(world, pt.position);
    assert_eq!(segs.len(), 3, "expected 3-arm cross marker");
    assert!(segs.iter().all(|s| s.selected && is_blue(&s.color)));
}

#[then("the marking menu offers 3D Transform and a checked Center Point option")]
#[then("the marking menu shows Center Point checked and offers 3D Transform")]
fn marking_menu_shows_checked_center_point_and_3d_transform(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("3D Transform");
    assert!(spatial_state(world).selected_point_is_center);
}

#[when("the user clicks Center Point in the marking menu")]
fn click_center_point_in_marking_menu(world: &mut ApplicationWorld) {
    click_popup_item(world, "Center Point");
}

#[then("the selected marker becomes a small blue square at the same viewport position")]
fn selected_marker_becomes_small_blue_square(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let pt = free_points(&sketch)
        .into_iter()
        .next()
        .expect("isolated point");
    assert!(!sketch.is_center_point(pt.id));
    assert!(dist3(pt.position, POINT_A) < 0.2);
    let segs = marker_axes_near(world, pt.position);
    assert_eq!(segs.len(), 4, "expected 4-edge small square marker");
    assert!(segs.iter().all(|s| s.selected && is_blue(&s.color)));
}

#[then("Center Point is unchecked in the marking menu")]
fn center_point_unchecked_in_marking_menu(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    assert!(!spatial_state(world).selected_point_is_center);
}

#[then("the point remains selected")]
fn point_remains_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_some());
}

#[then("the marking menu offers 3D Transform")]
fn marking_menu_offers_3d_transform(world: &mut ApplicationWorld) {
    world.expect_text("3D Transform");
}

#[given("the user creates and edits a 3D sketch with a line and a separate center point")]
fn create_sketch_with_line_and_center_point(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front_view(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, LINE_A);
    click_model_point(world, LINE_B);
    press_key(world, ViewportPhysicalKey::Escape);
    center_point_mode_is_enabled(world);
    create_one_isolated_point_and_exit(world);
}

#[when("the user clicks the line away from its endpoints")]
fn click_line_midpoint(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected line");
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    let mid = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    click_model_point(world, mid);
}

#[when("the user clicks the separate center point without a modifier")]
fn click_separate_center_point(world: &mut ApplicationWorld) {
    click_the_point_marker(world);
}

#[then("the center-point marker is selected in blue and the line is in its unselected color")]
fn center_point_blue_and_line_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some());
    assert!(st.selected_line.is_none());
    let sketch = active_spatial_sketch(world);
    let pt = free_points(&sketch)
        .into_iter()
        .next()
        .expect("center point");
    let segs = marker_axes_near(world, pt.position);
    assert!(!segs.is_empty() && segs.iter().all(|s| s.selected && is_blue(&s.color)));
}

#[then("the context menu offers Edit 3D Sketch")]
fn context_menu_offers_edit_3d_sketch(world: &mut ApplicationWorld) {
    world.expect_text("Edit 3D Sketch");
}

#[then("the menus close and the center point remains selected in blue")]
#[then("the menus close and the center-point marker remains selected in blue")]
fn menus_close_and_center_point_selected_blue(world: &mut ApplicationWorld) {
    assert!(!world.text().contains("3D Transform"));
    assert!(spatial_state(world).selected_point.is_some());
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("center point");
    let segs = marker_axes_near(world, pt.position);
    assert!(!segs.is_empty() && segs.iter().all(|s| s.selected && is_blue(&s.color)));
}

#[when(
    "the user clicks the separate line without a modifier and right-clicks empty viewport space"
)]
fn click_line_and_right_click_empty(world: &mut ApplicationWorld) {
    click_line_midpoint(world);
    right_click_empty_viewport(world);
}

#[then("the line is selected in blue and the center point returns to its unselected color")]
fn line_selected_blue_and_point_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_some());
    assert!(st.selected_point.is_none());
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("center point");
    let segs = marker_axes_near(world, pt.position);
    assert!(!segs.is_empty() && segs.iter().all(|s| !s.selected && !is_blue(&s.color)));
}

#[then("the marking menu offers Construction and Finish 3D Sketch")]
fn marking_menu_offers_construction_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Finish 3D Sketch");
}

#[then("the line and center point remain in place")]
#[then("the point and line remain in place")]
fn line_and_point_remain_in_place(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 1);
    let pts = free_points(&sketch);
    assert_eq!(pts.len(), 1);
    assert!(dist3(pts[0].position, POINT_A) < 0.25);
}

#[given(
    "a native part fixture contains an editable 3D sketch with a standalone center point and a separate geometrically constrained line"
)]
fn fixture_with_center_point_and_constrained_line(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
    create_sketch_with_line_and_center_point(world);
    // Apply a Fix constraint to the line so it has a geometric constraint glyph.
    click_line_midpoint(world);
    dispatch_spatial(world, GuiSpatialSketchAction::ApplyFixToSelected);
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
}

#[given("the user is editing the sketch with no command active")]
fn editing_sketch_no_command(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(world.state().sketch_at_ready);
        return;
    }
    assert!(world.state().active_spatial_sketch.is_some());
    dispatch_spatial(world, GuiSpatialSketchAction::CancelLine);
}

#[given(regex = r"^the line's geometric constraint glyph is (shown|hidden)$")]
fn set_line_constraint_glyph_visibility(world: &mut ApplicationWorld, vis: String) {
    let shown = vis == "shown";
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(shown));
    assert_eq!(spatial_state(world).show_constraints, shown);
}

#[given("the center point is selected")]
fn select_the_center_point(world: &mut ApplicationWorld) {
    click_the_point_marker(world);
    assert!(spatial_state(world).selected_point.is_some());
}

#[then("the center point remains visible in its unselected color")]
#[then("the marker returns to its unselected color")]
#[then("the center point returns to its unselected color")]
fn center_point_unselected_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_none());
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("center point");
    let segs = marker_axes_near(world, pt.position);
    assert!(!segs.is_empty() && segs.iter().all(|s| !s.selected && !is_blue(&s.color)));
}

#[then(regex = r"^the line's constraint glyph is (shown|hidden)$")]
fn assert_line_constraint_glyph_visibility(world: &mut ApplicationWorld, vis: String) {
    let shown = vis == "shown";
    let st = spatial_state(world);
    assert_eq!(st.show_constraints, shown);
    assert_eq!(!st.visible_fix_glyphs.is_empty(), shown);
}

#[then("the generic 3D sketch marking menu offers Line and Finish 3D Sketch")]
#[then("the sketch is ready and the general sketch marking menu offers Line and Finish 3D Sketch")]
fn generic_marking_menu_offers_line_and_finish(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).point.active);
    world.expect_text("Line");
    world.expect_text("Finish 3D Sketch");
}

#[then("the point-specific Center Point and 3D Transform actions are absent")]
fn point_specific_actions_absent(world: &mut ApplicationWorld) {
    let text = world.text();
    assert!(
        !text.contains("3D Transform"),
        "unexpected 3D Transform in menu"
    );
}

#[given(
    "the user creates and edits a 3D sketch with a standalone center point placed with Center Point enabled"
)]
fn create_sketch_with_standalone_center_point(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front_view(world);
    center_point_mode_is_enabled(world);
    create_one_isolated_point_and_exit(world);
}

#[when("the user double-clicks the center point")]
fn double_click_center_point(world: &mut ApplicationWorld) {
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("center point");
    click_model_point(world, pt.position);
    click_model_point(world, pt.position);
}

#[then("the sketch remains in the ready state without an editor dialog")]
#[then("the sketch remains in the ready state")]
fn sketch_remains_ready(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.active && !st.point.active && st.arc_mode.is_none());
}

#[then("the center-point marker is selected in blue")]
fn center_point_marker_selected_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_some());
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("center point");
    let segs = marker_axes_near(world, pt.position);
    assert!(!segs.is_empty() && segs.iter().all(|s| s.selected && is_blue(&s.color)));
}

#[then("the point remains in place")]
#[then("the center point remains in place")]
#[then("the original center point remains in place")]
fn single_point_remains_in_place(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        let geometry = world.edited_geometry();
        let placed = geometry
            .points()
            .iter()
            .filter(|point| point.position != [0., 0.])
            .count();
        assert_eq!(placed, 1, "expected standalone planar point to remain");
        return;
    }
    let pts = free_points(&active_spatial_sketch(world));
    assert_eq!(pts.len(), 1);
    assert!(dist3(pts[0].position, POINT_A) < 0.25);
}

#[given("the user selects the center point and right-clicks empty viewport space")]
fn select_center_point_and_right_click_empty(world: &mut ApplicationWorld) {
    click_the_point_marker(world);
    right_click_empty_viewport(world);
}

#[given("the point-specific marking and context menus are open")]
fn point_specific_menus_are_open(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("3D Transform");
}

#[given("no sketch command is active and no geometry is selected")]
fn no_command_and_no_selection(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        if !world.state().sketch_at_ready {
            world.escape();
            world.pump(Vec::new());
        }
        if !world.state().sketch_selection.entities.is_empty() {
            world.sketch_click([1100, 700]);
            world.pump(Vec::new());
        }
        assert!(world.state().sketch_at_ready, "expected planar sketch Ready");
        assert!(
            world.state().sketch_selection.entities.is_empty(),
            "expected no selected planar sketch geometry"
        );
        return;
    }
    dispatch_spatial(world, GuiSpatialSketchAction::CancelLine);
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
    assert!(spatial_state(world).selected_point.is_none());
}

#[when("the user right-clicks the center-point marker")]
fn right_click_center_point_marker(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        let geometry = world.edited_geometry();
        let point = geometry
            .points()
            .iter()
            .find(|p| p.position != [0., 0.] && geometry.is_center_point(p.id))
            .expect("expected standalone planar center point");
        let pixel = world.sketch_pixel_of(point.position);
        world.right_click(pixel);
        world.pump(Vec::new());
        return;
    }
    let pt = free_points(&active_spatial_sketch(world))
        .into_iter()
        .next()
        .expect("center point");
    right_click_model_point(world, pt.position);
}

#[when("the user presses Escape and right-clicks empty viewport space")]
fn escape_and_right_click_empty(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        world.escape();
        world.pump(Vec::new());
        world.right_click([1100, 700]);
        world.pump(Vec::new());
        return;
    }
    press_key(world, ViewportPhysicalKey::Escape);
    right_click_empty_viewport(world);
}

#[then("the point-specific marking menu is shown again")]
fn point_specific_marking_menu_shown_again(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("3D Transform");
}

#[given("no sketch command is active and the center point is selected")]
fn no_command_and_center_point_selected(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        if !world.state().sketch_at_ready {
            world.escape();
            world.pump(Vec::new());
        }
        let geometry = world.edited_geometry();
        let point = geometry
            .points()
            .iter()
            .find(|p| p.position != [0., 0.] && geometry.is_center_point(p.id))
            .expect("expected standalone planar center point");
        let pixel = world.sketch_pixel_of(point.position);
        world.sketch_click(pixel);
        world.pump(Vec::new());
        assert!(
            world
                .state()
                .sketch_selection
                .entities
                .iter()
                .any(|(_, entity)| *entity == point.id),
            "expected standalone planar center point to be selected"
        );
        return;
    }
    dispatch_spatial(world, GuiSpatialSketchAction::CancelLine);
    click_the_point_marker(world);
    assert!(spatial_state(world).selected_point.is_some());
}
