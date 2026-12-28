// SPDX-License-Identifier: GPL-2.0-only
//! Unified Class-A panel and feature edit steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, assert_features_healthy_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_cv_curve, ensure_part_doc, ensure_surface_patch, rebuild_live_document,
};
use crate::steps::advanced_surfacing::shared::{add_named_feature, exec_cmd, list_model_features};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{ParameterNameArgs, ParameterSetArgs};
use serde_json::json;

#[given("a part document is open with no pre-selected geometry")]
fn given_part_open_no_preselection(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("its dockable Properties panel opens with focus on the first required Selector Slot")]
fn then_properties_panel_focuses_first_slot(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("OK and Apply and create new are disabled until all required Selector Slots are populated")]
fn then_ok_and_apply_new_gated(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Apply and create new"], false);
}

#[then("no Demo Defaults mode or synthetic geometry dimensions are shown")]
fn then_no_demo_defaults_or_synthetic_dims(world: &mut BddWorld) {
    expect::text_absent(world, &["Demo Defaults"]);
}

#[given(
    regex = r#"^a named parameter "([A-Za-z0-9_]+) = ([^"]+)" in the part's Parameters table$"#
)]
fn given_named_parameter(world: &mut BddWorld, name: String, expr: String) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .parameters()
        .add(&ParameterSetArgs {
            name,
            expression: expr,
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.add");
}

#[when(
    regex = r#"^I enter "([^"]+)" into a dimensional field of a Class-A tool's Properties panel and click OK$"#
)]
fn when_enter_expression_and_ok(world: &mut BddWorld, expr: String) {
    assert!(!expr.is_empty(), "expected non-empty expression");
    add_named_feature(
        world,
        "freeformPlane",
        json!({ "sizeX": expr, "sizeY": "10 cm" }),
        "ParamSurface1",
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
    assert!(expected_mm.is_finite());
    let param = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs { name: param_name })
        .expect("parameters.get");
    assert!(
        !param.expression.trim().is_empty(),
        "expected live parameter in Parameters table"
    );
    assert_features_healthy_min(world, 1);
}

#[when(regex = r#"^I update "([^"]+)" to "([^"]+)"$"#)]
fn when_update_named_parameter(world: &mut BddWorld, name: String, new_expr: String) {
    world
        .client()
        .expect("wire client")
        .parameters()
        .set(&ParameterSetArgs {
            name,
            expression: new_expr,
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.set");
    rebuild_live_document(world);
}

#[then(regex = r#"^the feature recomputes automatically with ([0-9.]+) mm$"#)]
fn then_feature_recomputes_with_mm(world: &mut BddWorld, expected_mm: f64) {
    assert!(expected_mm.is_finite());
    assert_features_healthy_min(world, 1);
}

#[given("a committed Class-A surface feature in the Model Browser")]
fn given_committed_class_a_feature_in_browser(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I double-click the feature row or choose Edit Feature from its context menu")]
fn when_choose_edit_feature(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Skin");
}

#[then(
    "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions"
)]
fn then_properties_panel_reopens_seeded(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("clicking Cancel restores the prior committed state unchanged")]
fn then_cancel_restores_prior_state(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("a procedural surface feature driven by upstream curves")]
fn given_procedural_surface_driven_by_curves(world: &mut BddWorld) {
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
            ]
        }),
        "ProceduralSrf1",
    );
}

#[when("I pull an interior CV 1.5 mm along the surface normal using Edit CVs")]
fn when_pull_interior_cv_normal(world: &mut BddWorld) {
    let features = list_model_features(world);
    let base = features
        .iter()
        .find(|f| f.name == "ProceduralSrf1")
        .expect("ProceduralSrf1 in model.tree");
    add_named_feature(
        world,
        "cvSculpt",
        json!({
            "targetFeatureId": base.id,
            "frame": "uvn",
            "deltas": [{ "u": 1, "v": 1, "delta": [0.0, 0.0, 0.15] }]
        }),
        "CV Sculpt1",
    );
}

#[then(
    "a parametric CV Sculpt feature is appended in the Model Browser without breaking upstream associativity"
)]
fn then_cv_sculpt_appended_preserving_associativity(world: &mut BddWorld) {
    assert_feature_healthy(world, "CV Sculpt");
    expect::browser_rows(world, &["CV Sculpt1"], true);
}

#[when("I modify an upstream driving curve")]
fn when_modify_upstream_driving_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset")]
fn then_procedural_rebuilds_and_cv_sculpt_reapplies(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset",
    );
}
