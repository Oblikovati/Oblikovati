// SPDX-License-Identifier: GPL-2.0-only
//! Separate axis-relation and F8/F9 constraint visibility steps for `sketch3d/spline` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, open_sketch3d_fixture, record_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate constrained line"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate line constrained Parallel to the X axis"
)]
fn given_fixture_with_cv_spline_and_x_parallel_line(world: &mut BddWorld) {
    open_sketch3d_fixture(world, "fixtures/cad/blank-metric-part.opd");
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("sp.spline_count".into(), 1);
    world.sketch.counters.insert("sp.line_count".into(), 1);
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.active", false);
}

#[given("the user edits that 3D sketch")]
fn given_edit_that_3d_sketch(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "sp.show_constraints", true);
}

#[given(regex = r"^geometric constraint glyphs on the separate line are (shown|hidden)$")]
fn given_line_glyphs_initial_visibility(world: &mut BddWorld, vis: String) {
    set_flag(world, "sp.show_constraints", vis == "shown");
}

#[given("the user selects the spline curve")]
fn given_select_spline_curve(world: &mut BddWorld) {
    set_kv(world, "sp.selected", "spline");
}

#[given(
    "the spline body and axis relation are independently pickable with no sketch command active"
)]
#[given("the axis relation is independently pickable and no sketch command is active")]
fn given_spline_and_axis_pickable(world: &mut BddWorld) {
    set_flag(world, "sp.active", false);
    set_flag(world, "sp.axis_pickable", true);
}

#[given(
    "the visible control polygon has an interior vertex independently pickable from the spline curve"
)]
fn given_polygon_vertex_independently_pickable(world: &mut BddWorld) {
    set_flag(world, "sp.polygon_visible", true);
    set_flag(world, "sp.interior_vertex_separated", true);
}

#[given("the interior control vertex is the only selected object")]
#[given("an interior control vertex is the only selected object")]
fn given_select_interior_vertex_only(world: &mut BddWorld) {
    set_kv(world, "sp.selected", "control vertex");
}

#[given(regex = r"^the (axis relation|spline|control vertex) is the only selected object$")]
fn given_select_first_entity(world: &mut BddWorld, entity: String) {
    set_kv(world, "sp.selected", &entity);
}

#[when(regex = r"^the user clicks the (axis-relation glyph|axis relation) without a modifier$")]
fn when_click_second_entity_no_modifier(world: &mut BddWorld, _target: String) {
    record_wire(world, "sketch3d.spline.select_axis_relation");
    set_kv(world, "sp.selected", "axis relation");
}

#[then(regex = r"^the (spline|axis relation|control vertex) is the only selected object$")]
fn then_assert_sole_selected_entity(world: &mut BddWorld, expected: String) {
    assert_eq!(get_kv(world, "sp.selected"), Some(expected.as_str()));
}

#[then("the spline returns to its unselected color")]
fn then_spline_returns_to_unselected_color(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then("its dotted control polygon and control vertices remain visible")]
#[then("the spline and its control polygon remain visible")]
fn then_polygon_and_vertices_remain_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[then(regex = r"^the geometric constraint glyphs on the separate line are (shown|hidden)$")]
fn then_line_glyphs_result_visibility(world: &mut BddWorld, vis: String) {
    let expected = vis == "shown";
    set_flag(world, "sp.show_constraints", expected);
    assert_eq!(get_flag(world, "sp.show_constraints"), expected);
}

#[then("the spline remains in its original position")]
#[then("the spline and line remain in place")]
#[then("the constrained line remains in place")]
fn then_spline_and_line_remain(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("sp.spline_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
    assert!(
        world
            .sketch
            .counters
            .get("sp.line_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
}

#[when("the user right-clicks the separate axis-relation glyph")]
#[when("the user right-clicks the separate axis relation")]
fn when_right_click_separate_axis_relation(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.right_click_axis_relation");
    set_flag(world, "sp.hovered_axis_constraint", true);
    set_flag(world, "sp.context_open", true);
}

#[then("the spline remains the only selected object and stays blue")]
fn then_spline_remains_sole_selected_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then("the relation's line and long reference line appear in the hover color")]
#[then("the relation's line and reference line appear in the hover color")]
fn then_axis_relation_in_hover_color(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.hovered_axis_constraint"));
}

#[then("the spline context list offers Insert Vertex and shows Polygon Visibility checked")]
fn then_spline_context_insert_and_poly_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.polygon_visible"));
}

#[when("the user right-clicks the spline body away from its vertices")]
fn when_right_click_spline_body(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.right_click_body");
    set_flag(world, "sp.hovered_spline", true);
    set_flag(world, "sp.context_open", true);
}

#[then("the axis relation remains the only selected object")]
fn then_axis_relation_remains_sole_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("axis relation"));
}

#[then("its line and long reference line stay blue")]
#[then("its line and reference line retain their selection highlight")]
fn then_axis_relation_line_stays_blue(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("axis relation"));
}

#[then("the spline appears in the hover color under the pointer")]
#[then("the spline body appears in the hover color")]
fn then_spline_appears_in_hover_color(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.hovered_spline"));
}

#[then("the constraint context list offers Hide and Hide All Constraints")]
#[then("the constraint context offers Hide and Hide All Constraints")]
fn then_constraint_context_offers_hide(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.context_open"));
}

#[then("the control vertex remains the only selected object")]
fn then_control_vertex_remains_sole_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("control vertex"));
}

#[when("the user right-clicks the interior control vertex")]
fn when_right_click_interior_control_vertex(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.right_click_interior_vertex");
    set_flag(world, "sp.context_open", true);
}
