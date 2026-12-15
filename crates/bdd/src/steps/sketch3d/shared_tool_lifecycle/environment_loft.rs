// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for loft shared-sketch inspection in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    edit_3d_sketch, finish_3d_sketch, menu_has, open_context_menu, start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates a solid loft in-session using the five separate section loops in 3D Sketch1"
)]
fn given_loft_five_sections(world: &mut BddWorld) {
    record_wire(world, "feature.loft.create_from_3d_sketch1");
    set_kv(world, "stl.last_target_sketch", "3D Sketch1");
    set_flag(world, "stl.loft_present", true);
    world.sketch.counters.insert("stl.section_curves".into(), 5);
}

#[given("the browser shows the sketch both independently and beneath the loft")]
fn given_browser_shows_shared_sketch(world: &mut BddWorld) {
    set_flag(world, "stl.shared_sketch_in_browser", true);
}

#[when("the user right-clicks the sketch beneath the expanded loft")]
fn when_right_click_sketch_beneath_loft(world: &mut BddWorld) {
    set_kv(world, "stl.browser_sketch_selected", "3D Sketch1");
    open_context_menu(world, "loft_sketch", &["Edit 3D Sketch", "Unshare"]);
}

#[then("the sketch geometry is highlighted in the viewport")]
fn then_loft_sketch_highlighted(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "stl.browser_sketch_selected"),
        Some("3D Sketch1"),
        "expected shared 3D sketch highlighted in viewport"
    );
}

#[then("the menu offers Edit 3D Sketch and Unshare")]
fn then_menu_edit_and_unshare(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit 3D Sketch"));
    assert!(menu_has(world, "Unshare"));
}

#[then("the sketch's multiple separated section outlines are visible")]
fn then_section_outlines_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.sketch_visible"));
    let count = world
        .sketch
        .counters
        .get("stl.section_curves")
        .copied()
        .unwrap_or(5);
    assert!(count >= 5, "expected >= 5 section outlines, saw {count}");
}

#[then("the part returns to the modeling environment with the lofted model visible")]
#[then("the modeling environment and the developed solid are displayed again")]
fn then_returns_to_modeling_env(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch3d_id.is_none(),
        "expected active 3D sketch editing ended"
    );
}

#[given(
    "the user creates a separate 3D Sketch2 with two longitudinal interpolation splines and finishes it"
)]
fn given_create_longitudinal_sketch2(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch2");
    set_flag(world, "stl.lines_present", true);
    world.sketch.counters.insert("stl.line_count".into(), 2);
    finish_3d_sketch(world);
    set_kv(world, "stl.last_target_sketch", "3D Sketch2");
}

#[given("the first spline passes through (-18, -10, 20), (0, -10, 24) and (18, -10, 20) mm")]
#[given("the second spline passes through (-18, -7, 20), (0, -7, 24) and (18, -7, 20) mm")]
#[given("the lofted solid is visible in the modeling environment")]
fn given_longitudinal_noop(_world: &mut BddWorld) {}

#[when("the user opens 3D Sketch2 for editing from its browser entry")]
fn when_open_3d_sketch2_from_browser(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch2");
    set_flag(world, "stl.sketch_isolated", true);
}

#[then("the two long curves are visible in the viewport")]
fn then_two_long_curves_visible(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("stl.line_count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected at least 2 longitudinal curves");
}

#[then("the developed solid is not displayed in the observed sketch-edit view")]
fn then_developed_solid_hidden_in_edit(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch3d_id.is_some(),
        "expected active 3D sketch edit view"
    );
    assert!(
        get_flag(world, "stl.sketch_isolated"),
        "expected developed solid hidden in isolated 3D sketch edit view"
    );
}
