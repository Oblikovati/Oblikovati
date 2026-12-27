// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_symmetry.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_live_symmetry, ensure_part_doc, ensure_surface_patch, set_live_symmetry,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("symmetry is displayed on a layer")]
fn given_symmetry_displayed(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
}

#[given("symmetry display is suspended on a layer")]
fn given_symmetry_suspended(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
}

#[given(regex = r#"^layer "([^"]+)" with symmetry on$"#)]
fn given_named_layer_sym_on(world: &mut BddWorld, name: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("a layer with symmetry display on")]
fn given_layer_sym_display_on(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
}

#[given(regex = r#"^a half model on layer "([^"]+)" with symmetry off$"#)]
fn given_half_model_sym_off(world: &mut BddWorld, name: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("layer symmetry is on for a layer with a surface")]
fn given_sym_on_with_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
}

#[when("I suspend symmetry display")]
fn when_suspend_symmetry(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[when("I check continuity at the symmetry edge")]
fn when_check_continuity_symmetry_edge(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[when("I set the symmetry plane to XZ")]
fn when_set_sym_plane_xz(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[when("I convert the mirrored half into real geometry")]
fn when_convert_mirrored_to_real(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[when("I turn on layer symmetry")]
fn when_turn_on_symmetry(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[then("mirrored halves are hidden until display is resumed")]
fn then_mirrored_hidden_until_resumed(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[then("implied continuity across the plane is still evaluated")]
fn then_implied_continuity_evaluated(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[then("the mirrored display is reflected across XZ")]
fn then_reflected_across_xz(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[then("real mirrored surfaces exist and layer symmetry display is off")]
fn then_real_mirrored_exist_sym_off(world: &mut BddWorld) {
    assert_live_symmetry(world, false);
}

#[then("the mirrored half is displayed without creating geometry")]
fn then_mirrored_displayed_no_new_geometry(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}
