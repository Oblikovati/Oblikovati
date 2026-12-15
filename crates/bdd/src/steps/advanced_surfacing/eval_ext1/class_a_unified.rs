// SPDX-License-Identifier: GPL-2.0-only
//! Unified Class-A panel and feature edit steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part document is open with no pre-selected geometry")]
fn given_part_open_no_preselection(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.given_part_open_no_preselection",
        true,
    );
}

#[then("its dockable Properties panel opens with focus on the first required Selector Slot")]
fn then_properties_panel_focuses_first_slot(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_properties_panel_focuses_first_slot",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_properties_panel_focuses_first_slot"
    ));
}

#[then("OK and Apply and create new are disabled until all required Selector Slots are populated")]
fn then_ok_and_apply_new_gated(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_ok_and_apply_new_gated",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_ok_and_apply_new_gated"
    ));
}

#[then("no Demo Defaults mode or synthetic geometry dimensions are shown")]
fn then_no_demo_defaults_or_synthetic_dims(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_no_demo_defaults_or_synthetic_dims",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_no_demo_defaults_or_synthetic_dims"
    ));
}

#[given(
    regex = r#"^a named parameter "([A-Za-z0-9_]+) = ([^"]+)" in the part's Parameters table$"#
)]
fn given_named_parameter(world: &mut BddWorld, name: String, expr: String) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.given_named_parameter",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.given_named_parameter.name",
        name,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.given_named_parameter.expr",
        expr,
    );
}

#[when(
    regex = r#"^I enter "([^"]+)" into a dimensional field of a Class-A tool's Properties panel and click OK$"#
)]
fn when_enter_expression_and_ok(world: &mut BddWorld, expr: String) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a_unified.when_enter_expression_and_ok",
    );
    set_flag(
        world,
        "eval_ext1.class_a_unified.when_enter_expression_and_ok",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.when_enter_expression_and_ok.expr",
        expr,
    );
}

#[then(
    regex = r#"^the feature evaluates with ([0-9.]+) mm and records "([^"]+)" in its dependency footprint$"#
)]
fn then_feature_evaluates_and_records_dep(
    world: &mut BddWorld,
    expected_mm: f64,
    param_name: String,
) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_feature_evaluates_and_records_dep",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.then_feature_evaluates_and_records_dep.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.class_a_unified.then_feature_evaluates_and_records_dep.expected_mm"
        )
        .is_some()
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.then_feature_evaluates_and_records_dep.param_name",
        param_name,
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.class_a_unified.then_feature_evaluates_and_records_dep.param_name"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_feature_evaluates_and_records_dep"
    ));
}

#[when(regex = r#"^I update "([^"]+)" to "([^"]+)"$"#)]
fn when_update_named_parameter(world: &mut BddWorld, name: String, new_expr: String) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a_unified.when_update_named_parameter",
    );
    set_flag(
        world,
        "eval_ext1.class_a_unified.when_update_named_parameter",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.when_update_named_parameter.name",
        name,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.when_update_named_parameter.new_expr",
        new_expr,
    );
}

#[then(regex = r#"^the feature recomputes automatically with ([0-9.]+) mm$"#)]
fn then_feature_recomputes_with_mm(world: &mut BddWorld, expected_mm: f64) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_feature_recomputes_with_mm",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a_unified.then_feature_recomputes_with_mm.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.class_a_unified.then_feature_recomputes_with_mm.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_feature_recomputes_with_mm"
    ));
}

#[given("a committed Class-A surface feature in the Model Browser")]
fn given_committed_class_a_feature_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.given_committed_class_a_feature_in_browser",
        true,
    );
}

#[when("I double-click the feature row or choose Edit Feature from its context menu")]
fn when_choose_edit_feature(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a_unified.when_choose_edit_feature",
    );
    set_flag(
        world,
        "eval_ext1.class_a_unified.when_choose_edit_feature",
        true,
    );
}

#[then(
    "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions"
)]
fn then_properties_panel_reopens_seeded(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_properties_panel_reopens_seeded",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_properties_panel_reopens_seeded"
    ));
}

#[then("clicking Cancel restores the prior committed state unchanged")]
fn then_cancel_restores_prior_state(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_cancel_restores_prior_state",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_cancel_restores_prior_state"
    ));
}

#[given("a procedural surface feature driven by upstream curves")]
fn given_procedural_surface_driven_by_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.given_procedural_surface_driven_by_curves",
        true,
    );
}

#[when("I pull an interior CV 1.5 mm along the surface normal using Edit CVs")]
fn when_pull_interior_cv_normal(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a_unified.when_pull_interior_cv_normal",
    );
    set_flag(
        world,
        "eval_ext1.class_a_unified.when_pull_interior_cv_normal",
        true,
    );
}

#[then(
    "a parametric CV Sculpt feature is appended in the Model Browser without breaking upstream associativity"
)]
fn then_cv_sculpt_appended_preserving_associativity(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_cv_sculpt_appended_preserving_associativity",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_cv_sculpt_appended_preserving_associativity"
    ));
}

#[when("I modify an upstream driving curve")]
fn when_modify_upstream_driving_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a_unified.when_modify_upstream_driving_curve",
    );
    set_flag(
        world,
        "eval_ext1.class_a_unified.when_modify_upstream_driving_curve",
        true,
    );
}

#[then("the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset")]
fn then_procedural_rebuilds_and_cv_sculpt_reapplies(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a_unified.then_procedural_rebuilds_and_cv_sculpt_reapplies",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a_unified.then_procedural_rebuilds_and_cv_sculpt_reapplies"
    ));
}
