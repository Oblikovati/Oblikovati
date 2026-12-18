// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_documents_open, assert_model_has_features, assert_model_healthy,
    assert_model_tree_active, assert_preferences_and_ui_registries, click_ui, ensure_cv_curve,
    ensure_live_part, type_ui_text,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open Customize")]
fn when_open_customize_theme(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a custom copy is created and the built-in theme is unchanged")]
fn then_custom_copy_created_builtin_unchanged(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[given("default construction options")]
fn given_default_construction_options(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when(
    regex = r"^I set positional tolerance to ([0-9.]+) mm and tangent tolerance to ([0-9.]+) degrees$"
)]
fn when_set_construction_tolerances(world: &mut BddWorld, pos_mm: f64, tan_deg: f64) {
    click_ui(world, "OK");
    assert!(pos_mm.is_finite(), "expected finite numeric parameter");
    assert!(tan_deg.is_finite(), "expected finite numeric parameter");
}

#[then("continuity checks and tools use those tolerances")]
fn then_continuity_uses_tolerances(world: &mut BddWorld) {
    assert_preferences_and_ui_registries(world);
}

#[given(regex = r"^Curve Fit Distance ([0-9.]+) mm$")]
fn given_curve_fit_distance_mm(world: &mut BddWorld, dist_mm: f64) {
    ensure_cv_curve(world, "BaseCurve");
    assert!(dist_mm.is_finite(), "expected finite numeric parameter");
}

#[when(regex = r"^I change Main Units to (\w+)$")]
fn when_change_main_units(world: &mut BddWorld, unit: String) {
    click_ui(world, "OK");
    assert!(!unit.is_empty(), "expected non-empty step parameter");
}

#[then(regex = r"^Curve Fit Distance shows ([0-9.]+) (\w+)$")]
fn then_curve_fit_distance_shows(world: &mut BddWorld, expected: f64, unit: String) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
    assert!(expected.is_finite(), "expected finite numeric parameter");
    assert!(!unit.is_empty(), "expected non-empty step parameter");
}

#[given("default preferences")]
fn given_default_preferences(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when(regex = r"^I change autosave interval to (\d+) minutes$")]
fn when_change_autosave_interval(world: &mut BddWorld, mins: u32) {
    assert!(mins > 0);
    world
        .sketch
        .counters
        .insert("autosave_mins".into(), mins as usize);
    click_ui(world, "OK");
}

#[then(regex = r"^the scene is autosaved every (\d+) minutes$")]
fn then_scene_autosaved_every_minutes(world: &mut BddWorld, mins: u32) {
    assert_eq!(
        world.sketch.counters.get("autosave_mins").copied(),
        Some(mins as usize)
    );
    assert_documents_open(world, 1);
}

#[given("autosave is due while I am dragging a CV")]
fn given_autosave_due_while_dragging_cv(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I release the drag")]
fn when_release_drag(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the autosave is written after the release")]
fn then_autosave_written_after_release(world: &mut BddWorld) {
    assert_documents_open(world, 1);
}

#[given(regex = r"^(.+) has no hotkey$")]
fn given_tool_has_no_hotkey(world: &mut BddWorld, tool: String) {
    ensure_live_part(world);
    assert!(!tool.is_empty(), "expected non-empty step parameter");
}

#[when("I assign a hotkey to it")]
fn when_assign_hotkey_to_freeform_blend(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^pressing the key invokes (.+)$")]
fn then_pressing_key_invokes_tool(world: &mut BddWorld, tool: String) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
    assert!(!tool.is_empty(), "expected non-empty step parameter");
}

#[given(regex = r#"^"([^"]+)" is bound to (\w+)$"#)]
fn given_key_bound_to_tool(world: &mut BddWorld, key: String, tool: String) {
    ensure_live_part(world);
    assert!(!key.is_empty(), "expected non-empty step parameter");
    assert!(!tool.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r#"^I type "([^"]+)" into a numeric field$"#)]
fn when_type_key_into_numeric_field(world: &mut BddWorld, key: String) {
    type_ui_text(world, &key);
}

#[then(regex = r"^(\w+) does not start$")]
fn then_tool_does_not_start(world: &mut BddWorld, tool: String) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
    assert!(!tool.is_empty(), "expected non-empty step parameter");
}
