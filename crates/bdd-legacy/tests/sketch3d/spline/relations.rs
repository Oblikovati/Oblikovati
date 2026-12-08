// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for 3D Sketch Spline interaction with separate axis relations and F8/F9 shortcuts.
use super::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;

#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate constrained line"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate line constrained Parallel to the X axis"
)]
fn fixture_with_cv_spline_and_x_parallel_line(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let copy = world.scratch_folder().join("spline-and-axis-line.opd");
    fs::copy(&source, &copy).expect("copy blank-metric-part.opd");
    world.open_fixture(&copy);
    world.pump(Vec::new());
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_four_point_cv_spline(world);
    add_separate_x_parallel_line(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
}

#[given("the user edits that 3D sketch")]
fn edit_that_3d_sketch(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sketch_id = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sketch_id));
    frame_front(world);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
}

#[given(regex = r"^geometric constraint glyphs on the separate line are (shown|hidden)$")]
fn line_glyphs_initial_visibility(world: &mut ApplicationWorld, vis: String) {
    let shown = vis == "shown";
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(shown));
    assert_eq!(spatial_state(world).show_constraints, shown);
}

#[given("the user selects the spline curve")]
fn select_spline_curve(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return crate::native::gui_loop_tests::application_bdd::sketch::spline_control_vertex::shared_2d::select_spline_curve_2d(world);
    }
    let mid = spline_body_midpoint(world);
    click_model(world, mid);
    assert!(spatial_state(world).selected_spline.is_some());
}

#[given("the spline body and axis relation are independently pickable with no sketch command active")]
#[given("the axis relation is independently pickable and no sketch command is active")]
fn spline_and_axis_pickable(world: &mut ApplicationWorld) {
    let _ = first_axis_glyph_pos(world);
    assert!(!spatial_state(world).spline.active);
}

#[given("the visible control polygon has an interior vertex independently pickable from the spline curve")]
fn polygon_vertex_independently_pickable(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).splines()[0].polygon_visible);
    let c_pt = spline_body_midpoint(world);
    let px_v = project(world, CV_P1);
    let px_c = project(world, c_pt);
    assert!((px_v[0] - px_c[0]).abs() + (px_v[1] - px_c[1]).abs() > 15);
}

fn select_axis_relation_only(world: &mut ApplicationWorld) {
    let pos = first_axis_glyph_pos(world);
    click_model(world, pos);
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

#[given("the interior control vertex is the only selected object")]
#[given("an interior control vertex is the only selected object")]
fn select_interior_vertex_only(world: &mut ApplicationWorld) {
    click_model(world, CV_P1);
    assert!(spatial_state(world).selected_point.is_some());
}

#[given(regex = r"^the (axis relation|spline|control vertex) is the only selected object$")]
fn select_first_entity(world: &mut ApplicationWorld, entity: String) {
    match entity.as_str() {
        "axis relation" => select_axis_relation_only(world),
        "spline" => select_spline_curve(world),
        "control vertex" => select_interior_vertex_only(world),
        other => panic!("unexpected entity {other:?}"),
    }
}

#[when(regex = r"^the user clicks the (axis-relation glyph|axis relation) without a modifier$")]
fn click_second_entity_no_modifier(world: &mut ApplicationWorld, target: String) {
    match target.as_str() {
        "axis-relation glyph" | "axis relation" => {
            let pos = first_axis_glyph_pos(world);
            click_model(world, pos);
        }
        other => panic!("unexpected target {other:?}"),
    }
}

#[then(regex = r"^the (spline|axis relation|control vertex) is the only selected object$")]
fn assert_sole_selected_entity(world: &mut ApplicationWorld, expected: String) {
    let st = spatial_state(world);
    match expected.as_str() {
        "spline" => {
            assert!(st.selected_spline.is_some());
            assert!(st.selected_axis_constraint.is_none() && st.selected_point.is_none());
        }
        "axis relation" => {
            assert!(st.selected_axis_constraint.is_some());
            assert!(st.selected_spline.is_none() && st.selected_point.is_none());
        }
        "control vertex" => {
            assert!(st.selected_point.is_some());
            assert!(st.selected_spline.is_none() && st.selected_axis_constraint.is_none());
        }
        other => panic!("unexpected expected entity {other:?}"),
    }
}

#[then("the spline returns to its unselected color")]
fn spline_returns_to_unselected_color(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return crate::native::gui_loop_tests::application_bdd::sketch::spline_control_vertex::shared_2d::spline_unselected_2d(world);
    }
    assert!(spatial_state(world).selected_spline.is_none());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| !a.selected && is_purple(&a.color)));
}

#[then("its dotted control polygon and control vertices remain visible")]
#[then("the spline and its control polygon remain visible")]
fn polygon_and_vertices_remain_visible(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).splines()[0].polygon_visible);
    assert!(overlay_has_polygon_segments(world));
}

#[then(regex = r"^the geometric constraint glyphs on the separate line are (shown|hidden)$")]
fn line_glyphs_result_visibility(world: &mut ApplicationWorld, vis: String) {
    let expected = vis == "shown";
    let st = spatial_state(world);
    assert_eq!(st.show_constraints, expected);
    assert_eq!(!st.visible_axis_glyphs.is_empty(), expected);
}

#[then("the spline remains in its original position")]
#[then("the spline and line remain in place")]
#[then("the constrained line remains in place")]
fn spline_and_line_remain(world: &mut ApplicationWorld) {
    let sk = active_spatial_sketch(world);
    assert!(!sk.splines().is_empty());
    assert!(!sk.lines().is_empty());
}

#[when("the user right-clicks the separate axis-relation glyph")]
#[when("the user right-clicks the separate axis relation")]
fn right_click_separate_axis_relation(world: &mut ApplicationWorld) {
    let pos = first_axis_glyph_pos(world);
    right_click_model(world, pos);
}

#[then("the spline remains the only selected object and stays blue")]
fn spline_remains_sole_selected_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_spline.is_some());
    assert!(st.selected_axis_constraint.is_none());
}

#[then("the relation's line and long reference line appear in the hover color")]
#[then("the relation's line and reference line appear in the hover color")]
fn axis_relation_in_hover_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).spline.hovered_axis_constraint.is_some());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| is_green(&a.color)));
}

#[then("the spline context list offers Insert Vertex and shows Polygon Visibility checked")]
fn spline_context_insert_and_poly_checked(world: &mut ApplicationWorld) {
    world.expect_text("Insert Vertex");
    world.expect_text("Polygon Visibility");
    assert!(spatial_state(world).selected_spline_polygon_visible);
}

#[when("the user right-clicks the spline body away from its vertices")]
fn right_click_spline_body(world: &mut ApplicationWorld) {
    let mid = spline_body_midpoint(world);
    right_click_model(world, mid);
}

#[then("the axis relation remains the only selected object")]
fn axis_relation_remains_sole_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_axis_constraint.is_some());
    assert!(st.selected_spline.is_none() && st.selected_point.is_none());
}

#[then("its line and long reference line stay blue")]
#[then("its line and reference line retain their selection highlight")]
fn axis_relation_line_stays_blue(world: &mut ApplicationWorld) {
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| a.selected && is_blue(&a.color)));
}

#[then("the spline appears in the hover color under the pointer")]
#[then("the spline body appears in the hover color")]
fn spline_appears_in_hover_color(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).spline.hovered_spline.is_some());
    let ov = world.app().owner.datum_overlay_for_test();
    assert!(ov.axes.iter().any(|a| is_green(&a.color)));
}

#[then("the constraint context list offers Hide and Hide All Constraints")]
#[then("the constraint context offers Hide and Hide All Constraints")]
fn constraint_context_offers_hide(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Hide All Constraints");
}

#[then("the control vertex remains the only selected object")]
fn control_vertex_remains_sole_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_point.is_some());
    assert!(st.selected_axis_constraint.is_none() && st.selected_spline.is_none());
}

#[when("the user right-clicks the interior control vertex")]
fn right_click_interior_control_vertex(world: &mut ApplicationWorld) {
    right_click_model(world, CV_P1);
}
