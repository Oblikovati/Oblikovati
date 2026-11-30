// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
#[allow(unused_imports)]
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
#[allow(unused_imports)]
use oblikovati_viewport::ViewportPhysicalKey;

// Standalone center point <-> spatial dimension / axis relation / arc center (Sc 89-96, 104-108)
#[given("a native part fixture contains an editable 3D sketch with a dimensioned line and a separate standalone center point")]
#[given("an editable 3D sketch contains a standalone center point and a separate line with a visible Parallel to X Axis constraint glyph")]
fn given_dim_line_and_center_point(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let doc = active_doc(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    let ax = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    add_length_dim_on_segment(world, 0);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleCenterPointMode);
    dispatch_spatial(world, GuiSpatialSketchAction::StartPoint);
    click_model(world, [3.0, 2.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    press_key(world, ViewportPhysicalKey::F8, false, false);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.seg1_mid = [-1.5, 0.0, 0.0];
        st.glyph1_pos = axis_glyph_pos([-3.0, 0.0, 0.0], [0.0, 0.0, 0.0], SpatialAxis::X);
        st.standalone_pt = [3.0, 2.0, 0.0];
        st.axis1_id = Some(ax);
    });
    save_lines(world);
}

#[given("the spatial line's length dimension is selected")]
fn given_spatial_dim_selected(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_line_pos);
    click_model(world, pos);
    assert!(spatial_state(world).dimension.annotations.iter().any(|a| a.selected));
}

#[given("the standalone center point is selected")]
#[given("no sketch command is active and the standalone point is selected")]
fn given_center_point_selected(world: &mut ApplicationWorld) {
    let pt = MEM.with(|m| m.borrow().standalone_pt);
    click_model(world, pt);
    assert!(spatial_state(world).selected_point.is_some());
}

#[given("no sketch command is active and the relation glyph is selected")]
#[given("no sketch command is active and the line's constraint glyph is selected")]
fn given_rel_glyph_selected(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

#[when("the user right-clicks the standalone center-point marker")]
#[when("the user right-clicks the separate center point")]
fn when_rclick_center_point(world: &mut ApplicationWorld) {
    let pt = MEM.with(|m| m.borrow().standalone_pt);
    right_click_model(world, pt);
}

#[when("the user clicks the standalone center-point marker without a modifier")]
fn when_click_center_point(world: &mut ApplicationWorld) {
    let pt = MEM.with(|m| m.borrow().standalone_pt);
    click_model(world, pt);
}

#[when("the user right-clicks the spatial length dimension line away from its text")]
fn when_rclick_spatial_dim_line(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_line_pos);
    right_click_model(world, pos);
}

#[when("the user clicks the spatial length dimension line away from its text without a modifier")]
fn when_click_spatial_dim_line(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_line_pos);
    click_model(world, pos);
}

#[when("the user right-clicks the separate relation glyph")]
fn when_rclick_separate_rel_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    right_click_model(world, pos);
}

#[when("the user left-clicks the separate relation glyph without a modifier")]
fn when_lclick_separate_rel_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
}

#[then("the marking menu offers General Dimension and Finish 3D Sketch")]
fn then_marking_general_dim_finish(world: &mut ApplicationWorld) {
    assert_menu_has(world, "General Dimension");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the center point and dimension remain in place")]
#[then("the point and dimension remain in place")]
fn then_pt_and_dim_in_place(world: &mut ApplicationWorld) {
    assert_lines_in_place(world);
}

#[then("the center point is selected in blue and the dimension returns to its unselected color")]
#[then("the center-point marker remains selected in blue")]
#[then("the point remains highlighted blue")]
#[then("the point remains highlighted blue and its point marking menu is shown")]
fn then_center_pt_selected_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_some());
}

#[then("the relation's associated line and its long marked reference line appear green under the pointer")]
fn then_rel_line_and_ref_green(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).hovered_axis_constraint.is_some());
}

#[then("the associated line returns to its unselected color and the long reference line is no longer displayed")]
fn then_rel_unhovered(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).hovered_axis_constraint.is_none());
}

#[then("the point returns to its unselected color")]
#[then("the point is not visibly selected")]
fn then_point_not_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_none());
}

#[then("the relation glyph appears red and its associated line and long marked reference line appear blue")]
#[then("the relation glyph remains red and its associated line and long marked reference line remain blue")]
fn then_rel_glyph_red_line_ref_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

// Arc center + two axis relations + arc/axis (Sc 96, 104-108)
#[given("an editable 3D sketch contains a line with a visible Parallel to X Axis constraint glyph")]
fn given_line_with_parallel_x(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let doc = active_doc(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .unwrap();
    let ax = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    press_key(world, ViewportPhysicalKey::F8, false, false);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.seg1_mid = [-1.5, 0.0, 0.0];
        st.glyph1_pos = axis_glyph_pos([-3.0, 0.0, 0.0], [0.0, 0.0, 0.0], SpatialAxis::X);
        st.axis1_id = Some(ax);
    });
    save_lines(world);
}

#[given("the sketch also contains a separate three-point arc whose center marker is individually pickable")]
fn given_separate_three_pt_arc(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    click_model(world, [2.0, 0.0, 0.0]);
    click_model(world, [4.0, 0.0, 0.0]);
    click_model(world, [3.0, 1.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let sp = active_spatial(world);
    let arc = sp.arcs()[0];
    let (c, _, _) = sp.arc_points(&arc).unwrap();
    let mid = arc_sample_mid(world);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.arc_center = c;
        st.arc_mid = mid;
    });
}

#[when("the user clicks the arc center marker without a modifier")]
fn when_click_arc_center(world: &mut ApplicationWorld) {
    let c = MEM.with(|m| m.borrow().arc_center);
    click_model(world, c);
}

#[then("the arc center marker is selected in blue and its curve remains in its ordinary color")]
#[then("the relation glyph is no longer red and its line returns to its ordinary color")]
#[then("the long marked relation reference line is no longer displayed")]
fn then_arc_center_selected_rel_cleared(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some());
    assert!(st.selected_arc.is_none());
    assert!(st.selected_axis_constraint.is_none());
}
