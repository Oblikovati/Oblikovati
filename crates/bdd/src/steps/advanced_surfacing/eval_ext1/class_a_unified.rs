// SPDX-License-Identifier: GPL-2.0-only
//! Unified Class-A panel and feature edit steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    double_click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, rebuild_live_document,
    set_normal_debug, tap_named_key,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part document is open with no pre-selected geometry")]
fn given_part_open_no_preselection(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("its dockable Properties panel opens with focus on the first required Selector Slot")]
fn then_properties_panel_focuses_first_slot(_world: &mut BddWorld) {
    expect::not_implemented(
        "its dockable Properties panel opens with focus on the first required Selector Slot",
    );
}

#[then("OK and Apply and create new are disabled until all required Selector Slots are populated")]
fn then_ok_and_apply_new_gated(_world: &mut BddWorld) {
    expect::not_implemented(
        "OK and Apply and create new are disabled until all required Selector Slots are populated",
    );
}

#[then("no Demo Defaults mode or synthetic geometry dimensions are shown")]
fn then_no_demo_defaults_or_synthetic_dims(_world: &mut BddWorld) {
    expect::not_implemented("no Demo Defaults mode or synthetic geometry dimensions are shown");
}

#[given(
    regex = r#"^a named parameter "([A-Za-z0-9_]+) = ([^"]+)" in the part's Parameters table$"#
)]
fn given_named_parameter(world: &mut BddWorld, name: String, expr: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
    assert!(!expr.is_empty(), "expected non-empty step parameter");
}

#[when(
    regex = r#"^I enter "([^"]+)" into a dimensional field of a Class-A tool's Properties panel and click OK$"#
)]
fn when_enter_expression_and_ok(world: &mut BddWorld, expr: String) {
    tap_named_key(world, "Return");
    assert!(!expr.is_empty(), "expected non-empty step parameter");
}

#[then(
    regex = r#"^the feature evaluates with ([0-9.]+) mm and records "([^"]+)" in its dependency footprint$"#
)]
fn then_feature_evaluates_and_records_dep(
    _world: &mut BddWorld,
    _expected_mm: f64,
    _param_name: String,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[when(regex = r#"^I update "([^"]+)" to "([^"]+)"$"#)]
fn when_update_named_parameter(world: &mut BddWorld, name: String, new_expr: String) {
    rebuild_live_document(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
    assert!(!new_expr.is_empty(), "expected non-empty step parameter");
}

#[then(regex = r#"^the feature recomputes automatically with ([0-9.]+) mm$"#)]
fn then_feature_recomputes_with_mm(
    _world: &mut BddWorld,
    _expected_mm: f64,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[given("a committed Class-A surface feature in the Model Browser")]
fn given_committed_class_a_feature_in_browser(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I double-click the feature row or choose Edit Feature from its context menu")]
fn when_choose_edit_feature(world: &mut BddWorld) {
    double_click_ui(world, "Surface");
}

#[then(
    "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions"
)]
fn then_properties_panel_reopens_seeded(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions",
    );
}

#[then("clicking Cancel restores the prior committed state unchanged")]
fn then_cancel_restores_prior_state(_world: &mut BddWorld) {
    expect::not_implemented("clicking Cancel restores the prior committed state unchanged");
}

#[given("a procedural surface feature driven by upstream curves")]
fn given_procedural_surface_driven_by_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I pull an interior CV 1.5 mm along the surface normal using Edit CVs")]
fn when_pull_interior_cv_normal(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then(
    "a parametric CV Sculpt feature is appended in the Model Browser without breaking upstream associativity"
)]
fn then_cv_sculpt_appended_preserving_associativity(_world: &mut BddWorld) {
    expect::not_implemented(
        "a parametric CV Sculpt feature is appended in the Model Browser without breaking upstream associativity",
    );
}

#[when("I modify an upstream driving curve")]
fn when_modify_upstream_driving_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset")]
fn then_procedural_rebuilds_and_cv_sculpt_reapplies(_world: &mut BddWorld) {
    expect::not_implemented(
        "the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset",
    );
}
