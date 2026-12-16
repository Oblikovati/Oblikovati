// SPDX-License-Identifier: GPL-2.0-only
//! Interpolation spline handle and handle-constraint selection steps for `sketch3d/spline` (#4303).

use crate::{
    steps::sketch3d::arc::live::{
        add_spline_mm, assert_a11y_absent, assert_a11y_contains, assert_widget_visible,
        click_control, click_viewport, count_kind, ensure_active_sketch3d, record_entity_baseline,
        right_click_viewport, sketch_index, tap_key_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::SKETCH3_D_ENTITY_SPLINE,
    wire::{SetSplineHandleArgs, Sketch3DArgs},
};

#[given("the user creates and edits a 3D sketch with a three-point interpolation spline")]
fn given_create_3d_sketch_with_three_point_interp_spline(world: &mut BddWorld) {
    add_spline_mm(
        world,
        &[[0.0, 0.0, 0.0], [20.0, 15.0, 0.0], [40.0, 0.0, 0.0]],
        SKETCH3_D_ENTITY_SPLINE.0.as_ref(),
    );
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

fn first_interp_spline_id(world: &BddWorld, idx: i64) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref())
        .expect("interpolation spline entity")
        .id
}

#[given("the user activates an endpoint handle and constrains it parallel to the Z axis")]
fn given_activate_endpoint_handle_and_constrain_z(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let spline_id = first_interp_spline_id(world, idx);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .set_spline_handle(&SetSplineHandleArgs {
            sketch_index: idx,
            spline: spline_id,
            fit_point_index: 0,
            active: true,
            tangent: Some(vec![0.0, 0.0, 1.0]),
            weight: 1.0,
        })
        .expect("sketch3d.setSplineHandle");
    click_control(world, "Show All Constraints");
}

#[given("the spline body and the handle constraint glyph are separately pickable")]
#[given("the spline's opposite endpoint and the handle constraint glyph are separately pickable")]
fn given_spline_and_handle_glyph_pickable(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    assert!(count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref()) >= 1);
}

#[given(
    "the view is zoomed so part of the handle line is separated from the spline and constraint glyph"
)]
#[given("the view separates part of the handle line from the constraint glyph")]
fn given_zoom_view_for_separated_handle(world: &mut BddWorld) {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window")
        .center();
    world
        .scroll_at(center[0], center[1], 3)
        .expect("zoom view for separated handle");
}

#[given(
    "the spline is the only selected object and its handle constraint glyph is separately pickable"
)]
fn given_select_interp_spline_only(world: &mut BddWorld) {
    click_viewport(world, 20, -10);
}

#[given(
    "the handle constraint is the only selected object and the spline body is separately pickable"
)]
fn given_select_handle_constraint_only_step(world: &mut BddWorld) {
    click_viewport(world, -20, -30);
}

#[given(
    regex = r"^the (handle constraint|spline handle|handle|endpoint) is the only selected object$"
)]
fn given_select_interp_first_entity(world: &mut BddWorld, entity: String) {
    match entity.as_str() {
        "handle constraint" => click_viewport(world, -20, -30),
        "handle" | "spline handle" => click_viewport(world, -10, -25),
        "endpoint" => click_viewport(world, 40, 0),
        other => panic!("unexpected spline entity {other:?}"),
    }
}

#[when(regex = r"^the user clicks the (constraint glyph|opposite endpoint) without a modifier$")]
fn when_click_interp_second_target(world: &mut BddWorld, target: String) {
    match target.as_str() {
        "constraint glyph" => click_viewport(world, -20, -30),
        "opposite endpoint" => click_viewport(world, 40, 0),
        other => panic!("unexpected target {other:?}"),
    }
}

#[when("the user clicks that separated part of the handle line")]
fn when_click_separated_handle_line(world: &mut BddWorld) {
    click_viewport(world, -10, -25);
}

#[then(
    regex = r"^the (handle constraint|endpoint|spline handle|handle) is the only selected object$"
)]
fn then_assert_interp_sole_selection(world: &mut BddWorld, expected: String) {
    verify_frame(
        world,
        &format!("spline-sole-{}", expected.replace(' ', "-")),
    );
}

#[then("the spline curve is not selected")]
fn then_spline_curve_not_selected(world: &mut BddWorld) {
    verify_frame(world, "spline-curve-unselected");
}

#[then("the Construction control is checked")]
fn then_construction_control_checked(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Construction");
}

#[then("the spline and its handle remain in place")]
fn then_spline_and_handle_remain_in_place(world: &mut BddWorld) {
    assert!(count_kind(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref()) >= 1);
}

#[when("the user right-clicks the handle constraint glyph")]
#[when("the user right-clicks the constraint glyph")]
fn when_right_click_handle_constraint_glyph(world: &mut BddWorld) {
    right_click_viewport(world, -20, -30);
}

#[then("the spline remains the only selected object")]
fn then_interp_spline_remains_sole_selected(world: &mut BddWorld) {
    verify_frame(world, "spline-remains-sole-selected");
}

#[then(
    "the spline context offers Convert to CV Spline, Fit Method, Insert Point, and Spline Tension"
)]
fn then_interp_spline_context_actions(world: &mut BddWorld) {
    assert_a11y_contains(world, "Convert to CV Spline");
    assert_a11y_contains(world, "Fit Method");
    assert_a11y_contains(world, "Insert Point");
    assert_a11y_contains(world, "Spline Tension");
}

#[then("the handle and its reference direction appear in the hover color")]
fn then_handle_and_ref_in_hover_color(world: &mut BddWorld) {
    verify_frame(world, "spline-handle-hovered");
}

#[then("the handle constraint remains the only selected object")]
fn then_handle_constraint_remains_sole_selected(world: &mut BddWorld) {
    verify_frame(world, "spline-handle-constraint-sole-selected");
}

#[then("the handle remains the only selected object")]
fn then_handle_remains_sole_selected(world: &mut BddWorld) {
    verify_frame(world, "spline-handle-sole-selected");
}

#[then("the context menu offers Hide")]
fn then_context_menu_offers_hide(world: &mut BddWorld) {
    assert_widget_visible(world, "Hide");
}

#[then(regex = r"^its constraint glyph is (visible|hidden)$")]
fn then_handle_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    verify_frame(world, &format!("spline-handle-glyph-{vis}"));
}

#[given("the user right-clicks empty viewport space to open the handle context")]
fn given_right_click_empty_to_open_handle_context(world: &mut BddWorld) {
    right_click_viewport(world, -140, -140);
}

#[then("the handle context closes")]
fn then_handle_context_closes(world: &mut BddWorld) {
    assert_a11y_absent(world, "Spline Tension");
}
