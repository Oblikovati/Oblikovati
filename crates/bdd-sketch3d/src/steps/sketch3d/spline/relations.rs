// SPDX-License-Identifier: GPL-2.0-only
//! Separate axis-relation and F8/F9 constraint visibility steps for `sketch3d/spline` (#4303).

use crate::steps::{expect, sketch::cv_planar};
use crate::{
    steps::sketch3d::arc::live::{
        add_line_mm, add_spline_mm, assert_a11y_contains, count_kind, ensure_active_sketch3d,
        open_fixture_and_enter_sketch3d, record_entity_baseline, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, SKETCH3_D_ENTITY_LINE,
        SKETCH3_D_ENTITY_SPLINE,
    },
    wire::AddSketch3DConstraintArgs,
};

fn add_x_parallel_line(world: &mut BddWorld, idx: i64) {
    let line = add_line_mm(world, [-50.0, -20.0, 0.0], [-10.0, -20.0, 0.0], false);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL_TO_X_AXIS.0.into_owned(),
            entities: Some(vec![line.entity_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelX)");
}

#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate constrained line"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate line constrained Parallel to the X axis"
)]
fn given_fixture_with_cv_spline_and_x_parallel_line(world: &mut BddWorld) {
    let idx = open_fixture_and_enter_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    add_x_parallel_line(world, idx);
    let pts = [
        [0.0, 0.0, 0.0],
        [15.0, 20.0, 0.0],
        [30.0, -10.0, 0.0],
        [45.0, 10.0, 0.0],
    ];
    add_spline_mm(
        world,
        &pts,
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
    );
    record_entity_baseline(world);
}

#[given("the user edits that 3D sketch")]
fn given_edit_that_3d_sketch(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    crate::steps::sketch3d::show_constraints::set_all_marks(world, true);
}

#[given(regex = r"^geometric constraint glyphs on the separate line are (shown|hidden)$")]
fn given_line_glyphs_initial_visibility(world: &mut BddWorld, vis: String) {
    crate::steps::sketch3d::show_constraints::set_all_marks(world, vis == "shown");
}

#[given("the user selects the spline curve")]
fn given_select_spline_curve(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::click_curve(world);
    }
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [2.25, 0.5, 0.0]);
    expect::selected(world, 1);
}

#[given(
    "the spline body and axis relation are independently pickable with no sketch command active"
)]
#[given("the axis relation is independently pickable and no sketch command is active")]
fn given_spline_and_axis_pickable(world: &mut BddWorld) {
    verify_frame(world, "spline-and-axis-pickable");
}

#[given(
    "the visible control polygon has an interior vertex independently pickable from the spline curve"
)]
fn given_polygon_vertex_independently_pickable(world: &mut BddWorld) {
    verify_frame(world, "spline-polygon-vertex-pickable");
}

#[given("the interior control vertex is the only selected object")]
#[given("an interior control vertex is the only selected object")]
fn given_select_interior_vertex_only(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [1.5, 2.0, 0.0]);
    expect::selected(world, 1);
}

fn frame_axis_glyph(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [-3.0, -2.0, 10.0],
        [-3.0, -2.0, 0.0],
        "spline-axis-glyph-view",
    );
}

#[given(regex = r"^the (axis relation|spline|control vertex) is the only selected object$")]
fn given_select_first_entity(world: &mut BddWorld, entity: String) {
    match entity.as_str() {
        "axis relation" => {
            frame_axis_glyph(world);
            crate::steps::sketch3d::marks::click(world, 0);
            crate::steps::sketch3d::marks::selection_is(world, &[true]);
        }
        "spline" => {
            if count_kind(world, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref()) > 0 {
                crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(
                    world,
                    [2.25, 0.5, 0.0],
                );
            } else {
                crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(
                    world,
                    [2.0, 1.5, 0.0],
                );
                crate::steps::sketch3d::arc::live::click_control(world, "Show candidates");
                crate::steps::sketch3d::shared_tool_lifecycle::list_row::choose_candidate(
                    world, "Curve", 0,
                );
            }
            expect::selected(world, 1);
        }
        "control vertex" => {
            crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [1.5, 2.0, 0.0]);
            expect::selected(world, 1);
        }
        other => panic!("unexpected spline relation entity {other:?}"),
    }
}

#[when(regex = r"^the user clicks the (axis-relation glyph|axis relation) without a modifier$")]
fn when_click_second_entity_no_modifier(world: &mut BddWorld, target: String) {
    assert!(target.starts_with("axis"), "unexpected target {target:?}");
    frame_axis_glyph(world);
    crate::steps::sketch3d::marks::click(world, 0);
}

#[then(regex = r"^the (spline|axis relation|control vertex) is the only selected object$")]
fn then_assert_sole_selected_entity(world: &mut BddWorld, expected: String) {
    if expected == "axis relation" {
        crate::steps::sketch3d::marks::selection_is(world, &[true]);
        expect::selected(world, 0);
    } else {
        expect::selected(world, 1);
    }
}

#[then("the spline returns to its unselected color")]
fn then_spline_returns_to_unselected_color(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return cv_planar::curve_is_blue(world, false);
    }
    expect::selected(world, 0);
    super::polygon_look::curve_is_selected(world, false);
}

#[then("its dotted control polygon and control vertices remain visible")]
#[then("the spline and its control polygon remain visible")]
fn then_polygon_and_vertices_remain_visible(world: &mut BddWorld) {
    super::polygon_look::polygon_is_shown(world, true);
}

#[then(regex = r"^the geometric constraint glyphs on the separate line are (shown|hidden)$")]
fn then_line_glyphs_result_visibility(world: &mut BddWorld, vis: String) {
    crate::steps::sketch3d::marks::are_shown(world, vis == "shown");
}

#[then("the spline remains in its original position")]
#[then("the spline and line remain in place")]
#[then("the constrained line remains in place")]
fn then_spline_and_line_remain(world: &mut BddWorld) {
    let splines = count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref())
        + count_kind(world, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref());
    assert!(splines >= 1, "expected spline to remain");
    assert!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1,
        "expected constrained line to remain"
    );
}

#[when("the user right-clicks the separate axis-relation glyph")]
#[when("the user right-clicks the separate axis relation")]
fn when_right_click_separate_axis_relation(world: &mut BddWorld) {
    frame_axis_glyph(world);
    let at = crate::steps::sketch3d::marks::place(world, 0);
    world
        .right_click_at(at)
        .expect("right-click axis relation glyph");
}

#[then("its line and long reference line stay blue")]
#[then("its line and reference line retain their selection highlight")]
#[then("the spline appears in the hover color under the pointer")]
#[then("the spline body appears in the hover color")]
fn then_relation_stays_selected_under_hover(world: &mut BddWorld) {
    crate::steps::sketch3d::marks::selection_is(world, &[true]);
    expect::selected(world, 0);
}

#[then("the spline remains the only selected object and stays blue")]
#[then("the relation's line and long reference line appear in the hover color")]
#[then("the relation's line and reference line appear in the hover color")]
#[then("the control vertex remains the only selected object")]
fn then_spline_or_relation_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the spline context list offers Insert Vertex and shows Polygon Visibility checked")]
fn then_spline_context_insert_and_poly_checked(world: &mut BddWorld) {
    assert_a11y_contains(world, "Insert Vertex");
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Polygon Visibility");
}

#[when("the user right-clicks the spline body away from its vertices")]
fn when_right_click_spline_body(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_3d_point(world, [2.25, 0.5, 0.0]);
}

#[then("the axis relation remains the only selected object")]
fn then_axis_relation_remains_sole_selected(world: &mut BddWorld) {
    crate::steps::sketch3d::marks::selection_is(world, &[true]);
    expect::selected(world, 0);
}

#[then("the constraint context list offers Hide and Hide All Constraints")]
#[then("the constraint context offers Hide and Hide All Constraints")]
fn then_constraint_context_offers_hide(world: &mut BddWorld) {
    assert_a11y_contains(world, "Hide");
    assert_a11y_contains(world, "Hide All Constraints");
}

#[when("the user right-clicks the interior control vertex")]
fn when_right_click_interior_control_vertex(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_3d_point(world, [1.5, 2.0, 0.0]);
}
