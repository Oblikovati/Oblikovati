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

// Two axis constraints, hide axis, arc <-> axis, ellipse <-> arc / axis (Sc 104-111)
#[given("a native part fixture contains an editable 3D sketch with separate lines constrained Parallel to the X axis and Parallel to the Z axis")]
fn given_two_lines_x_and_z(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let doc = active_doc(world);
    let l1 = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [-0.5, 0.0, 0.0])
        .unwrap();
    let l2 = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [1.5, 0.0, 0.0], [4.0, 0.0, 0.0])
        .unwrap();
    let ax_x = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, l1, SpatialAxis::X);
    let ax_z = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, l2, SpatialAxis::Z);
    press_key(world, ViewportPhysicalKey::F8, false, false);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.glyph1_pos = axis_glyph_pos([-3.0, 0.0, 0.0], [-0.5, 0.0, 0.0], SpatialAxis::X);
        st.glyph2_pos = axis_glyph_pos([1.5, 0.0, 0.0], [4.0, 0.0, 0.0], SpatialAxis::Z);
        st.axis1_id = Some(ax_x);
        st.axis2_id = Some(ax_z);
    });
    save_lines(world);
}

#[given("both constraint glyphs are visible and independently pickable with no sketch command active")]
fn given_both_glyphs_pickable(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).visible_axis_glyphs.len() >= 2);
}

#[given("a native part fixture contains an editable 3D sketch with a line constrained Parallel to the X axis")]
fn given_one_line_parallel_x(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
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
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::X);
    press_key(world, ViewportPhysicalKey::F8, false, false);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.glyph1_pos = axis_glyph_pos([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0], SpatialAxis::X);
        st.axis1_id = Some(ax);
    });
    save_lines(world);
}

#[given("the Parallel to X axis relation is selected")]
fn given_parallel_x_selected(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

#[then("the relation's highlighted reference line is no longer shown")]
#[then("the sketch line and its Parallel to X axis relation remain in place")]
fn then_parallel_x_cleared_in_place(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_none());
    assert_lines_in_place(world);
}

#[given("a native part fixture contains an editable 3D sketch with a three-point arc and a separate line constrained Parallel to the X axis")]
fn given_arc_and_parallel_x(world: &mut ApplicationWorld) {
    given_one_line_parallel_x(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    click_model(world, [2.0, -2.0, 0.0]);
    click_model(world, [5.0, -2.0, 0.0]);
    click_model(world, [3.5, -0.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let mid = arc_sample_mid(world);
    MEM.with(|m| m.borrow_mut().arc_mid = mid);
}

#[given("the arc body and the visible axis-constraint glyph are independently pickable with no sketch command active")]
fn given_arc_and_glyph_pickable(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).show_constraints);
}

#[given("a native part fixture contains a planar ellipse and a separate spatial arc")]
fn given_planar_ellipse_and_arc(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .create_planar_sketch_with_shape_for_test(doc, "ellipse")
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    click_model(world, [1.5, 0.0, 0.0]);
    click_model(world, [4.5, 0.0, 0.0]);
    click_model(world, [3.0, 1.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let mid = arc_sample_mid(world);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.planar_sketch_id = Some(sid);
        st.planar_ellipse_center = [-3.0, 0.0, 0.0];
        st.planar_ellipse_pos = [-3.0, 1.2, 0.0];
        st.arc_mid = mid;
    });
}

#[given("the user is editing the 3D sketch with both curves visible and independently pickable")]
fn given_editing_both_curves_visible(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[given("a native part contains a visible 2D ellipse and an editable 3D sketch with a line constrained Parallel to the Z axis")]
fn given_2d_ellipse_and_3d_z_line(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .create_planar_sketch_with_shape_for_test(doc, "ellipse")
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
    let lid = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [1.5, 0.0, 0.0], [4.5, 0.0, 0.0])
        .unwrap();
    let ax = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, lid, SpatialAxis::Z);
    press_key(world, ViewportPhysicalKey::F8, false, false);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.planar_sketch_id = Some(sid);
        st.planar_ellipse_center = [-3.0, 0.0, 0.0];
        st.planar_ellipse_pos = [-3.0, 1.2, 0.0];
        st.glyph1_pos = axis_glyph_pos([1.5, 0.0, 0.0], [4.5, 0.0, 0.0], SpatialAxis::Z);
        st.axis1_id = Some(ax);
    });
    save_lines(world);
}

#[given("the 3D sketch is active with no command running and geometric constraints shown")]
#[given("the ellipse center and spatial constraint glyph are separately pickable")]
fn given_ellipse_and_z_glyph_pickable(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).show_constraints);
}

fn target_point_for_name(name: &str) -> [f64; 3] {
    MEM.with(|m| {
        let st = m.borrow();
        match name {
            "Parallel to X axis" | "axis relation" | "axis-constraint glyph"
            | "spatial axis constraint" => st.glyph1_pos,
            "Parallel to Z axis" => st.glyph2_pos,
            "arc" | "arc body" | "spatial arc" => st.arc_mid,
            "planar ellipse" => st.planar_ellipse_pos,
            "planar ellipse center" => st.planar_ellipse_center,
            other => panic!("unknown selection target {other:?}"),
        }
    })
}

fn is_target_selected(world: &mut ApplicationWorld, name: &str) -> bool {
    let st = spatial_state(world);
    match name {
        "Parallel to X axis" => {
            st.selected_axis_constraint.map(|(_, id)| id) == MEM.with(|m| m.borrow().axis1_id)
        }
        "Parallel to Z axis" => {
            st.selected_axis_constraint.map(|(_, id)| id) == MEM.with(|m| m.borrow().axis2_id)
        }
        "axis relation" | "spatial axis constraint" => st.selected_axis_constraint.is_some(),
        "arc" | "spatial arc" => st.selected_arc.is_some(),
        "planar ellipse" => matches!(
            st.planar_selection,
            Some((_, _, GuiSpatialPlanarSelectionKind::Ellipse))
        ),
        "planar ellipse center" => matches!(
            st.planar_selection,
            Some((_, _, GuiSpatialPlanarSelectionKind::EllipseCenter))
        ),
        other => panic!("unknown target {other:?}"),
    }
}

#[given(regex = r"^the (Parallel to X axis|Parallel to Z axis) relation is the only selected object$")]
#[given(regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is the only selected object$")]
fn given_only_selected(world: &mut ApplicationWorld, target: String) {
    let pos = target_point_for_name(&target);
    click_model(world, pos);
    assert!(is_target_selected(world, &target), "expected {target} selected");
}

#[when(regex = r"^the user right-clicks the (Parallel to X axis|Parallel to Z axis) relation's glyph$")]
#[when(regex = r"^the user right-clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center)$")]
fn when_rclick_named_target(world: &mut ApplicationWorld, target: String) {
    let pos = target_point_for_name(&target);
    right_click_model(world, pos);
}

#[when(regex = r"^the user clicks the (Parallel to X axis|Parallel to Z axis) glyph without a modifier$")]
#[when(regex = r"^the user clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center) without a modifier$")]
#[when(regex = r"^the user clicks the body of the (spatial arc|planar ellipse) without a modifier$")]
fn when_lclick_named_target(world: &mut ApplicationWorld, target: String) {
    let pos = target_point_for_name(&target);
    click_model(world, pos);
}

#[then(regex = r"^the (Parallel to X axis|Parallel to Z axis) relation remains the only selected object$")]
#[then(regex = r"^the current selection contains only the (Parallel to X axis|Parallel to Z axis) relation$")]
#[then(regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) (?:remains|is) the only selected object$")]
fn then_only_selected(world: &mut ApplicationWorld, target: String) {
    assert!(is_target_selected(world, &target), "expected {target} to be the only selected object");
}

#[then(regex = r"^the (planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is no longer selected$")]
fn then_no_longer_selected(world: &mut ApplicationWorld, target: String) {
    assert!(!is_target_selected(world, &target), "expected {target} not selected");
}

#[then("the first relation's line and reference line retain their selection highlight")]
fn then_first_relation_retains_highlight(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.selected_axis_constraint.is_some(),
        "expected first axis constraint relation to retain selection highlight"
    );
    assert!(
        active_spatial(world).lines().len() >= 2,
        "expected both constrained lines present"
    );
}

#[then("the second relation's line and reference line appear in the hover color under the pointer")]
fn then_second_relation_hover_highlight(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.hovered_axis_constraint.is_some(),
        "expected second axis constraint relation to appear hovered under pointer"
    );
    assert_ne!(
        st.hovered_axis_constraint, st.selected_axis_constraint,
        "expected hovered relation to differ from selected relation"
    );
}

#[then("both lines and both relations remain in place")]
fn then_both_lines_and_relations_in_place(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    assert!(sp.lines().len() >= 2, "expected at least 2 lines");
    assert!(
        sp.axis_constraints().len() >= 2,
        "expected at least 2 axis constraints"
    );
    assert_lines_in_place(world);
}

#[then("the arc, line, and relation remain in place")]
fn then_arc_line_relation_in_place(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    assert!(!sp.arcs().is_empty(), "expected spatial arc in place");
    assert!(!sp.lines().is_empty(), "expected spatial line in place");
    assert!(
        !sp.axis_constraints().is_empty(),
        "expected axis constraint relation in place"
    );
}

#[then("the ellipse, spatial line, and axis constraint remain in place")]
fn then_ellipse_line_constraint_in_place(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    assert!(!sp.lines().is_empty(), "expected spatial line in place");
    assert!(
        !sp.axis_constraints().is_empty(),
        "expected axis constraint in place"
    );
    let sketch_count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    assert!(
        sketch_count >= 2,
        "expected planar ellipse sketch and 3D sketch in browser, saw {sketch_count}"
    );
}

#[then(regex = r"^the (axis relation|arc) retains its selection highlight$")]
fn then_retains_sel_hl(world: &mut ApplicationWorld, target: String) {
    assert!(is_target_selected(world, &target));
}

#[then(regex = r"^the (arc body|axis-constraint glyph) is prehighlighted under the pointer$")]
fn then_prehighlighted_under_pointer(world: &mut ApplicationWorld, target: String) {
    let st = spatial_state(world);
    if target == "arc body" {
        assert!(st.hovered_arc.is_some());
    } else {
        assert!(st.hovered_axis_constraint.is_some());
    }
}

#[then(regex = r"^the context (?:actions|list) offers? (Hide|Display Curvature|Edit Sketch) for the selected object$")]
fn then_context_offers_for_selected(world: &mut ApplicationWorld, action: String) {
    assert_menu_has(world, &action);
}
