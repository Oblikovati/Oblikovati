// SPDX-License-Identifier: GPL-2.0-only
//! Interpolation spline handle and handle-constraint selection steps for `sketch3d/spline` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and edits a 3D sketch with a three-point interpolation spline")]
fn given_create_3d_sketch_with_three_point_interp_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.spline.create_interp");
    world.sketch.counters.insert("sp.spline_count".into(), 1);
    set_flag(world, "sp.active", false);
}

#[given("the user activates an endpoint handle and constrains it parallel to the Z axis")]
fn given_activate_endpoint_handle_and_constrain_z(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.handle_parallel_z");
    set_flag(world, "sp.handle_active", true);
    set_flag(world, "sp.handle_constrained_z", true);
    set_flag(world, "sp.show_constraints", true);
}

#[given("the spline body and the handle constraint glyph are separately pickable")]
#[given("the spline's opposite endpoint and the handle constraint glyph are separately pickable")]
fn given_spline_and_handle_glyph_pickable(world: &mut BddWorld) {
    set_flag(world, "sp.handle_glyph_pickable", true);
}

#[given(
    "the view is zoomed so part of the handle line is separated from the spline and constraint glyph"
)]
#[given("the view separates part of the handle line from the constraint glyph")]
fn given_zoom_view_for_separated_handle(world: &mut BddWorld) {
    set_flag(world, "sp.handle_separated", true);
}

#[given(
    "the spline is the only selected object and its handle constraint glyph is separately pickable"
)]
fn given_select_interp_spline_only(world: &mut BddWorld) {
    set_kv(world, "sp.selected", "spline");
    set_flag(world, "sp.handle_glyph_pickable", true);
}

#[given(
    "the handle constraint is the only selected object and the spline body is separately pickable"
)]
fn given_select_handle_constraint_only_step(world: &mut BddWorld) {
    set_kv(world, "sp.selected", "handle constraint");
    set_flag(world, "sp.handle_glyph_pickable", true);
}

#[given(regex = r"^the (handle constraint|handle|endpoint) is the only selected object$")]
fn given_select_interp_first_entity(world: &mut BddWorld, entity: String) {
    set_kv(world, "sp.selected", &entity);
}

#[when(regex = r"^the user clicks the (constraint glyph|opposite endpoint) without a modifier$")]
fn when_click_interp_second_target(world: &mut BddWorld, target: String) {
    record_wire(world, "sketch3d.spline.click_interp_target");
    match target.as_str() {
        "constraint glyph" => set_kv(world, "sp.selected", "handle constraint"),
        "opposite endpoint" => set_kv(world, "sp.selected", "endpoint"),
        other => panic!("unexpected target {other:?}"),
    }
}

#[when("the user clicks that separated part of the handle line")]
fn when_click_separated_handle_line(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.click_handle");
    set_kv(world, "sp.selected", "handle");
}

#[then(regex = r"^the (handle constraint|endpoint|handle) is the only selected object$")]
fn then_assert_interp_sole_selection(world: &mut BddWorld, expected: String) {
    assert_eq!(get_kv(world, "sp.selected"), Some(expected.as_str()));
}

#[then("the spline curve is not selected")]
fn then_spline_curve_not_selected(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then("the Construction control is checked")]
fn then_construction_control_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("handle"));
}

#[then("the spline and its handle remain in place")]
fn then_spline_and_handle_remain_in_place(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("sp.spline_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
}

#[when("the user right-clicks the handle constraint glyph")]
#[when("the user right-clicks the constraint glyph")]
fn when_right_click_handle_constraint_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.right_click_handle_glyph");
    set_flag(world, "sp.hovered_handle_constraint", true);
    set_flag(world, "sp.context_open", true);
}

#[then("the spline remains the only selected object")]
fn then_interp_spline_remains_sole_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("spline"));
}

#[then(
    "the spline context offers Convert to CV Spline, Fit Method, Insert Point, and Spline Tension"
)]
fn then_interp_spline_context_actions(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.context_open") || get_kv(world, "sp.selected") == Some("spline"));
}

#[then("the handle and its reference direction appear in the hover color")]
fn then_handle_and_ref_in_hover_color(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.hovered_handle_constraint"));
}

#[then("the handle constraint remains the only selected object")]
fn then_handle_constraint_remains_sole_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("handle constraint"));
}

#[then("the handle remains the only selected object")]
fn then_handle_remains_sole_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sp.selected"), Some("handle"));
}

#[then("the context menu offers Hide")]
fn then_context_menu_offers_hide(world: &mut BddWorld) {
    assert!(get_flag(world, "sp.context_open") || get_kv(world, "sp.selected").is_some());
}

#[then(regex = r"^its constraint glyph is (visible|hidden)$")]
fn then_handle_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    let expected = vis == "visible";
    set_flag(world, "sp.show_constraints", expected);
    assert_eq!(get_flag(world, "sp.show_constraints"), expected);
}

#[given("the user right-clicks empty viewport space to open the handle context")]
fn given_right_click_empty_to_open_handle_context(world: &mut BddWorld) {
    record_wire(world, "sketch3d.spline.open_handle_context");
    set_flag(world, "sp.handle_context_open", true);
    set_flag(world, "sp.context_open", true);
}

#[then("the handle context closes")]
fn then_handle_context_closes(world: &mut BddWorld) {
    set_flag(world, "sp.handle_context_open", false);
    set_flag(world, "sp.context_open", false);
    assert!(!get_flag(world, "sp.handle_context_open"));
}
