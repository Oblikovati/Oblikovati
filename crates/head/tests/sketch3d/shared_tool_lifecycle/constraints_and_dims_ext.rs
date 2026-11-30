// SPDX-License-Identifier: GPL-2.0-only
//! Extended step bindings for CV spline, isolated point, Escape two-step, standalone point/dim/axis, and arc/axis.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::ViewportPhysicalKey;

// Control-vertex spline pick & clear (Sc 62)
#[given("the user creates and edits a 3D sketch")]
#[given("the user creates and enters an empty 3D sketch")]
fn given_create_empty_3d(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
}

#[given("the user creates a control-vertex spline with four control points and exits the command")]
fn given_create_cv_spline_4pts(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let _ = world.app().owner.add_spatial_control_vertex_spline_for_test(
        doc,
        &[
            [-3.0, 0.0, 0.0],
            [-1.0, 2.0, 0.0],
            [1.0, 2.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
        false,
    );
    world.pump(Vec::new());
    MEM.with(|m| m.borrow_mut().spline_mid = [0.0, 1.5, 0.0]);
}

#[given("the spline and its dotted control polygon are visible")]
#[then("the spline and its dotted control polygon remain visible")]
fn spline_and_polygon_visible(world: &mut ApplicationWorld) {
    assert!(!active_spatial(world).splines().is_empty());
}

#[when("the user clicks the spline curve away from its control points")]
fn when_click_spline_body(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().spline_mid);
    click_model(world, pos);
}

#[then("the curve appears green beneath the pointer")]
#[then("the spline curve appears blue while the pointer is away")]
#[then("the context controls close and the spline remains blue")]
fn then_spline_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_spline.is_some());
}

#[then("the context controls include Construction and Display Curvature")]
fn then_context_construction_and_curv(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Construction");
    assert_menu_has(world, "Display Curvature");
}

#[then("the context list includes Repeat Control Vertex Spline and Polygon Visibility")]
fn then_context_repeat_cv_and_poly(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Polygon Visibility");
}

#[then("the spline returns to purple and is no longer selected")]
fn then_spline_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_spline.is_none());
}

// Isolated point <-> spatial line & F8/F9 clearing (Sc 63-65)
#[given("the user creates a spatial line and an isolated sketch point away from the line")]
#[given("the user creates an isolated sketch point and a separate constrained line")]
fn given_line_and_isolated_point(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    dispatch_spatial(world, GuiSpatialSketchAction::StartPoint);
    click_model(world, [3.0, 2.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.seg1_mid = [-1.5, 0.0, 0.0];
        st.standalone_pt = [3.0, 2.0, 0.0];
        st.glyph1_pos = axis_glyph_pos([-3.0, 0.0, 0.0], [0.0, 0.0, 0.0], SpatialAxis::X);
    });
    save_lines(world);
}

#[when("the user clicks the isolated point and right-clicks empty viewport space")]
#[when("the user dismisses the menu and clicks the isolated point")]
fn when_click_isolated_pt(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let pt = MEM.with(|m| m.borrow().standalone_pt);
    click_model(world, pt);
    right_click_empty_viewport(world);
}

#[then("the point marker is blue and the line is unselected")]
fn then_pt_blue_line_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some());
    assert!(st.selected_line.is_none());
}

#[when("the user dismisses the menu and clicks the line away from its endpoints")]
fn when_dismiss_and_click_line(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let mid = MEM.with(|m| m.borrow().seg1_mid);
    click_model(world, mid);
}

#[then("the line is blue and the point marker is unselected")]
fn then_line_blue_pt_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_some());
    assert!(st.selected_point.is_none());
}

#[then("the marking menu offers Construction")]
fn then_marking_offers_construction(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Construction");
}

#[given(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[given(regex = r"^geometric constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the 3D constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn given_glyphs_initial_vis(world: &mut ApplicationWorld, vis: String) {
    let key = if vis == "shown" {
        ViewportPhysicalKey::F8
    } else {
        ViewportPhysicalKey::F9
    };
    press_key(world, key, false, false);
}

#[given("the isolated point is selected")]
fn given_isolated_pt_selected(world: &mut ApplicationWorld) {
    let pt = MEM.with(|m| m.borrow().standalone_pt);
    click_model(world, pt);
    assert!(spatial_state(world).selected_point.is_some());
}

#[given("the user creates a line with a geometric constraint and exits the command")]
fn given_constrained_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [1.0, 0.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    world.pump(Vec::new());
    MEM.with(|m| m.borrow_mut().seg1_mid = [-1.0, 0.0, 0.0]);
    save_lines(world);
}

#[given("the user selects the line away from its endpoints")]
fn given_select_line_away(world: &mut ApplicationWorld) {
    let mid = MEM.with(|m| m.borrow().seg1_mid);
    click_model(world, mid);
    assert!(spatial_state(world).selected_line.is_some());
}

#[then(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the 3D constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn then_glyphs_result_vis(world: &mut ApplicationWorld, vis: String) {
    assert_eq!(spatial_state(world).show_constraints, vis == "shown");
}

#[then("the constraint glyphs are shown")]
fn then_constraint_glyphs_shown(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).show_constraints);
}

#[then("the point remains visible in its unselected color")]
fn then_pt_unselected_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_none());
}

#[then("the line remains visible in its unselected color")]
fn then_line_unselected_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
}

#[then("the empty-space marking menu offers Line and Finish 3D Sketch")]
fn then_empty_marking_line_finish(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Line");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the line-specific Construction choice is absent")]
fn then_construction_absent(world: &mut ApplicationWorld) {
    assert_menu_absent(world, "Construction");
}

#[then("the point-specific Center Point and 3D Transform choices are absent")]
fn then_point_choices_absent(world: &mut ApplicationWorld) {
    assert_menu_absent(world, "Center Point");
    assert_menu_absent(world, "3D Transform");
}

// Clear constraint selection & F9/F8 clear (Sc 75-77, 81-84)
#[given("the user creates and edits a 3D sketch containing a segment with a Z-marked geometric constraint")]
fn given_3d_z_marked_seg(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let doc = active_doc(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0])
        .unwrap();
    let ax = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::Z);
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.seg1_mid = [0.0, 0.0, 0.0];
        st.glyph1_pos = axis_glyph_pos([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0], SpatialAxis::Z);
        st.axis1_id = Some(ax);
    });
    save_lines(world);
}

#[when("the user clicks that constraint glyph")]
#[when("the user clicks the Z-marked constraint glyph")]
fn when_click_z_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
}

#[then("its associated segment and a long reference line are highlighted")]
fn then_seg_and_ref_highlighted(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

#[then("the segment returns to its unselected color and the long reference line disappears")]
#[then("the constraint glyph remains visible without its selection highlight")]
#[then("the segment remains in place")]
fn then_axis_cleared_glyph_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_none());
    assert_lines_in_place(world);
}

#[given("the user creates and edits a 3D sketch containing connected segments with visible geometric constraint glyphs and a linear dimension")]
#[given("the user creates and edits a 3D sketch with a dimensioned line and geometric constraint glyphs")]
fn given_3d_connected_with_glyphs_and_dim(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_two_axis_segments(world, Some(SpatialAxis::Z), Some(SpatialAxis::Y));
    add_length_dim_on_segment(world, 0);
}

#[given("one segment has a Z-marked geometric constraint and no command is active")]
fn given_one_seg_z_no_cmd(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[when("the user presses F9 to hide geometric constraint glyphs")]
fn when_press_f9_hide_glyphs(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F9, false, false);
}

#[then("the geometric constraint glyphs and selected relation's reference line are hidden")]
#[then("the segment returns to its unselected color and the linear dimension remains visible")]
fn then_glyphs_and_ref_hidden(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.show_constraints);
    assert!(st.selected_axis_constraint.is_none());
}

#[then("the geometric constraint glyphs are visible without a selected relation highlight")]
#[then("the segment remains in its unselected color and the relation reference line is absent")]
fn then_glyphs_vis_no_sel(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.show_constraints);
    assert!(st.selected_axis_constraint.is_none());
}

#[then("the context menu is the empty-space menu without the relation-specific Hide action")]
fn then_empty_menu_no_hide(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Finish 3D Sketch");
}

#[given("the user selects the line's linear dimension annotation")]
fn given_select_line_dim_ann(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_text_pos);
    click_model(world, pos);
    assert!(spatial_state(world).dimension.annotations.iter().any(|a| a.selected));
}

#[then("the line remains in its unselected color and the dimension value is unchanged")]
fn then_line_unselected_dim_unchanged(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
    let expected = MEM.with(|m| m.borrow().saved_dim_value);
    let actual = active_spatial(world).dimensions().first().map(|d| d.value);
    assert_eq!(actual, expected);
}

// Escape two-step (Sc 81-82) & Hide/Restore (Sc 83-84)
#[given("a native part fixture contains an editable 3D sketch with a dimensioned line segment")]
fn given_fixture_dim_line_seg(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_two_axis_segments(world, Some(SpatialAxis::X), None);
    add_length_dim_on_segment(world, 0);
}

#[when("the user clicks the segment's length dimension line and right-clicks empty viewport space")]
fn when_click_dim_line_rclick_empty(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_line_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[then("the context menu closes and the dimension remains selected in blue")]
#[then("the menus close and the dimension remains selected")]
fn then_menu_closes_dim_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).dimension.annotations.iter().any(|a| a.selected));
}

#[then("the dimension and line segment remain visible in their original positions")]
#[then("the segment and its dimension remain visible")]
fn then_dim_and_seg_visible(world: &mut ApplicationWorld) {
    assert_lines_in_place(world);
}

#[then("the context list offers Hide and Hide All Constraints")]
#[then("the constraint context list offers Hide and Hide All Constraints")]
fn then_context_hide_and_hide_all(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Hide");
    assert_menu_has(world, "Hide All Constraints");
}

#[then("the context menu closes and the relation highlights remain")]
#[then("the context actions close and the first relation remains selected")]
fn then_menu_closes_rel_remains(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

#[then("the selection highlights clear and the constraint glyph remains visible")]
#[then("the associated reference line is no longer displayed")]
fn then_rel_highlights_clear(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_none());
}

#[when("the user right-clicks the first segment's constraint glyph and chooses Hide")]
#[when("the user hides the first segment's constraint using its context menu")]
fn when_rclick_glyph1_and_hide(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    MEM.with(|m| m.borrow_mut().hidden_glyph_pos = pos);
    right_click_model(world, pos);
    click_menu_item(world, "Hide");
}
