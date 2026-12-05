// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for planar rectangle/dim/circle/ellipse cross-selection and axis/arc interactions.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::ViewportPhysicalKey;

// Planar rectangle & planar dimension while editing 3D sketch (Sc 66-67, 78)
#[given("the user creates a 2D sketch containing a rectangle and finishes it")]
fn given_2d_rect_finished(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .create_planar_sketch_with_shape_for_test(doc, "rectangle")
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.planar_sketch_id = Some(sid);
        st.planar_edge_pos = [-3.0, 0.0, 0.0];
    });
}

#[given("the user creates a 2D rectangle with a linear dimension on one edge and finishes the sketch")]
#[given("the user creates a 2D rectangle with a linear dimension and finishes the sketch")]
fn given_2d_rect_with_dim_finished(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .create_planar_sketch_with_shape_for_test(doc, "rectangle_dim")
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.planar_sketch_id = Some(sid);
        st.planar_edge_pos = [-3.0, 0.0, 0.0];
        st.planar_dim_pos = [-4.5, 0.0, 0.0];
    });
}

#[given("the user creates a 3D sketch containing a separate line segment")]
#[given("the user creates and edits a separate 3D sketch containing a geometrically constrained line")]
fn given_3d_separate_line(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let doc = active_doc(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [2.0, -1.5, 0.0], [5.0, -1.5, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    world.pump(Vec::new());
    MEM.with(|m| m.borrow_mut().seg1_mid = [3.5, -1.5, 0.0]);
    save_lines(world);
}

#[given("the user creates and edits a separate 3D sketch with a line segment and a linear dimension")]
fn given_3d_separate_line_and_dim(world: &mut ApplicationWorld) {
    given_3d_separate_line(world);
    add_length_dim_on_segment(world, 0);
}

#[given("the 3D sketch is being edited with the planar rectangle visible and no command active")]
#[given("the planar rectangle and both dimensions are visible and no command is active")]
#[given("the planar sketch and its dimension remain visible")]
fn given_planar_visible_3d_editing(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[given("the dimensioned planar edge is selected")]
fn given_planar_edge_selected(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_edge_pos);
    click_model(world, pos);
    assert!(spatial_state(world).planar_selection.is_some());
}

#[given("the user selects the planar linear dimension")]
fn given_select_planar_dim(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_dim_pos);
    click_model(world, pos);
    assert!(matches!(
        spatial_state(world).planar_selection,
        Some((_, _, GuiSpatialPlanarSelectionKind::Dimension))
    ));
}

#[when("the user clicks a planar rectangle edge away from its endpoints")]
#[when("the user clicks the same planar edge without a modifier and right-clicks empty viewport space")]
fn when_click_planar_rect_edge(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_edge_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[when("the user clicks the spatial segment without a modifier and right-clicks empty viewport space")]
fn when_click_spatial_seg_rclick(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().seg1_mid);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[when("the user clicks the planar dimension text without a modifier and right-clicks empty viewport space")]
fn when_click_planar_dim_rclick(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_dim_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[when("the user clicks the spatial dimension text without a modifier and right-clicks empty viewport space")]
fn when_click_spatial_dim_rclick(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_text_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[then("the planar edge appears selected in blue and the spatial segment remains unselected")]
#[then("the planar edge appears selected in blue and the spatial segment returns to its unselected color")]
fn then_planar_edge_blue_spatial_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.planar_selection.is_some());
    assert!(st.selected_line.is_none());
}

#[then("the spatial segment appears selected in blue and the planar edge returns to its unselected color")]
fn then_spatial_seg_blue_planar_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_some());
    assert!(st.planar_selection.is_none());
}

#[then("the marking menu offers Include Geometry and Finish 3D Sketch")]
fn then_marking_include_and_finish(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Include Geometry");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the context menu includes Edit 3D Sketch and Show Constraints")]
fn then_context_edit3d_show_constraints(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
    assert_menu_has(world, "Show Constraints");
}

#[then("the planar edge and spatial segment appear in their unselected color")]
fn then_planar_and_spatial_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !matches!(
            st.planar_selection,
            Some((_, _, GuiSpatialPlanarSelectionKind::Line))
        ),
        "expected planar edge unselected, saw {:?}",
        st.planar_selection
    );
    assert!(
        st.selected_line.is_none(),
        "expected spatial segment unselected"
    );
}

#[then("both sketches remain visible in place")]
#[then("the 2D rectangle and 3D line remain visible and the 3D sketch remains active")]
#[then("the planar circle remains visible and the spatial sketch remains active")]
fn then_both_sketches_in_place(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    assert!(sp.visible(), "expected active 3D sketch visible");
    assert!(
        !sp.lines().is_empty() || !sp.arcs().is_empty(),
        "expected 3D sketch geometry to remain in place"
    );
    let visible_sketches = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.iter().filter(|s| s.visible).count());
    assert!(
        visible_sketches >= 2,
        "expected both planar and 3D sketches visible, saw {visible_sketches}"
    );
}

#[then("the context menu includes Dimension Properties and Edit Sketch")]
fn then_context_dim_props_edit_sketch(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Dimension Properties");
    assert_menu_has(world, "Edit Sketch");
}

#[then("the spatial dimension appears selected in blue and the planar dimension returns to its unselected color")]
fn then_spatial_dim_blue_planar_cleared(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.dimension.annotations.iter().any(|a| a.selected));
    assert!(st.planar_selection.is_none());
}

#[then("the planar dimension remains visible in its unselected color with its value unchanged")]
fn then_planar_dim_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).planar_selection.is_none());
}

// Planar circle & center & spatial arc (Sc 97-103)
#[given("a native part fixture contains a 2D sketch with a circle and a separate 3D sketch")]
#[given("a native part fixture contains a 2D sketch with a circle and a separate 3D sketch with a geometric constraint")]
fn given_2d_circle_and_3d_sketch(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .create_planar_sketch_with_shape_for_test(doc, "circle")
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [2.0, -2.0, 0.0], [5.0, -2.0, 0.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.planar_sketch_id = Some(sid);
        st.planar_circle_center = [-3.0, 0.0, 0.0];
        st.planar_circle_pos = [-3.0, 1.8, 0.0];
    });
}

#[given("a native part fixture contains a planar circle and a separate spatial arc")]
fn given_planar_circle_and_spatial_arc(world: &mut ApplicationWorld) {
    given_2d_circle_and_3d_sketch(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    click_model(world, [1.5, 0.0, 0.0]);
    click_model(world, [4.5, 0.0, 0.0]);
    click_model(world, [3.0, 1.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let mid = arc_sample_mid(world);
    MEM.with(|m| m.borrow_mut().arc_mid = mid);
}

#[given("the user is editing the 3D sketch with the planar circle visible and no command active")]
#[given("the user is editing the 3D sketch with the circle visible and no command active")]
#[given("the circle perimeter is separately pickable")]
#[given("the circle center marker is separately pickable")]
fn given_circle_pickable_no_cmd(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[when("the user clicks the planar circle perimeter")]
fn when_click_planar_circle_perimeter(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_circle_pos);
    click_model(world, pos);
}

#[when("the user clicks the planar circle center marker")]
fn when_click_planar_circle_center(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_circle_center);
    click_model(world, pos);
}

#[then("the planar circle is selected in blue while the pointer is away")]
#[then("the context menu closes and the planar circle remains selected")]
#[then("the planar circle remains selected in blue")]
fn then_planar_circle_selected(world: &mut ApplicationWorld) {
    assert!(matches!(
        spatial_state(world).planar_selection,
        Some((_, _, GuiSpatialPlanarSelectionKind::Circle))
    ));
}

#[then("the planar circle center point is selected in blue while its perimeter remains in its ordinary color")]
#[then("the context menu closes and the planar circle center remains selected")]
#[then("the planar center point remains selected in blue")]
fn then_planar_circle_center_selected(world: &mut ApplicationWorld) {
    assert!(matches!(
        spatial_state(world).planar_selection,
        Some((_, _, GuiSpatialPlanarSelectionKind::CircleCenter))
    ));
}

#[then("the context list offers Edit Sketch and Display Curvature")]
fn then_context_edit_sketch_and_curv(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit Sketch");
    assert_menu_has(world, "Display Curvature");
}

#[then("the context list offers Edit Sketch")]
fn then_context_edit_sketch(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit Sketch");
}

#[then("the context list offers Edit 3D Sketch and Display Curvature")]
fn then_context_edit_3d_and_curv(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
    assert_menu_has(world, "Display Curvature");
}

#[then("the spatial sketch remains active")]
fn then_spatial_sketch_remains_active(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[given(regex = r"^the user selects the planar circle (perimeter|center marker)$")]
fn given_select_planar_circle_target(world: &mut ApplicationWorld, target: String) {
    let pos = MEM.with(|m| {
        if target == "perimeter" {
            m.borrow().planar_circle_pos
        } else {
            m.borrow().planar_circle_center
        }
    });
    click_model(world, pos);
    assert!(spatial_state(world).planar_selection.is_some());
}

#[given("the planar circle is selected and the spatial arc is separately pickable")]
fn given_circle_sel_arc_pickable(world: &mut ApplicationWorld) {
    when_click_planar_circle_perimeter(world);
    assert!(spatial_state(world).planar_selection.is_some());
}

#[given("the planar circle center is selected and the spatial arc is separately pickable")]
fn given_circle_center_sel_arc_pickable(world: &mut ApplicationWorld) {
    when_click_planar_circle_center(world);
    assert!(spatial_state(world).planar_selection.is_some());
}

#[given("the spatial arc is selected and the planar circle perimeter is separately pickable")]
#[given("the spatial arc is selected and the planar circle center is separately pickable")]
fn given_arc_sel_circle_pickable(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().arc_mid);
    click_model(world, pos);
    assert!(spatial_state(world).selected_arc.is_some());
}

#[when("the user right-clicks the spatial arc curve away from its endpoints")]
fn when_rclick_spatial_arc(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().arc_mid);
    right_click_model(world, pos);
}

#[when("the user right-clicks the planar circle perimeter")]
fn when_rclick_planar_circle_perimeter(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_circle_pos);
    right_click_model(world, pos);
}

#[when("the user right-clicks the planar circle center marker")]
fn when_rclick_planar_circle_center(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().planar_circle_center);
    right_click_model(world, pos);
}

#[then("the spatial arc is highlighted green under the pointer")]
fn then_spatial_arc_hovered(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).hovered_arc.is_some());
}

#[then("the spatial arc remains selected in blue")]
fn then_spatial_arc_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_arc.is_some());
}

#[then("the planar circle is highlighted green under the pointer")]
fn then_planar_circle_hovered(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).hovered_planar.is_some());
}
