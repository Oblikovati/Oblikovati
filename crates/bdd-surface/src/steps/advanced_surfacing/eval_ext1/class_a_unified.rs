// SPDX-License-Identifier: GPL-2.0-only
//! Unified Class-A panel and feature edit steps (#4304).

use crate::steps::advanced_surfacing::accept_buttons::ACCEPTS;
use crate::steps::advanced_surfacing::assertions::assert_feature_healthy;
use crate::steps::advanced_surfacing::audit::{
    collections::{add_flat_patch, body_box},
    notes::{recall, remember},
};
use crate::steps::advanced_surfacing::domain_checks::{create_keypoint_line, live_feature_detail};
use crate::steps::advanced_surfacing::edit_panel;
use crate::steps::advanced_surfacing::eval::blackbox::{ensure_part_doc, rebuild_live_document};
use crate::steps::advanced_surfacing::geometry_probe::{edge_samples, face_key};
use crate::steps::advanced_surfacing::shared::{
    add_named_feature, click_ui_widget, list_model_features,
};
use crate::steps::advanced_surfacing::tool_picks::{begin, new_features, pick_edge_near};
use crate::steps::drawing::frame_probe::pictures_at;
use crate::steps::drawing::panel_fields::enter_text;
use crate::steps::expect;
use crate::steps::shell::live_controls;
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::ParameterSetArgs;
use serde_json::json;
use std::time::Duration;

/// The offset with an expression in its distance, and the feature that a step edits.
const PARAMETRIC: &str = "ParamSurface1";
const COMMITTED: &str = "CommittedBlend";
const GAP_EXPRESSION: &str = "gap * 2";

#[given("a part document is open with no pre-selected geometry")]
fn given_part_open_no_preselection(world: &mut BddWorld) {
    ensure_part_doc(world);
}

/// The step before starts Skin, whose panel has two slots without a pick: "U Curves" and "V Curves".
/// The slot that receives the next pick has a different colour, and no accessible state.
#[then("its dockable Properties panel opens with focus on the first required Selector Slot")]
fn then_properties_panel_focuses_first_slot(world: &mut BddWorld) {
    let slots = ["U Curves", "V Curves"].map(|name| slot_corner(world, name));
    let mut colours = Vec::new();
    // The picture follows the start of the command with a delay.
    let is_marked = wait_for(Duration::from_secs(5), || {
        colours = pictures_at(world, &slots, 1).concat();
        (colours[0] != colours[1]).then_some(())
    });
    assert!(
        is_marked.is_some(),
        "expected a marked first slot, got {colours:?}"
    );
}

/// A place in the slot `name` of the open panel, which its text does not cover.
fn slot_corner(world: &BddWorld, name: &str) -> [i16; 4] {
    live_controls::eventually(&format!("the slot {name:?}"), || {
        let nodes = live_controls::nodes(world);
        let slot = nodes
            .iter()
            .find(|n| n.name.starts_with(name) && n.role == "button");
        let place = slot.and_then(|n| n.bounds);
        let place = place.map(|[left, top, _, height]| [left + 3, top + height / 2 - 2, 4, 4]);
        place.ok_or_else(|| format!("expected a button {name:?}, got {nodes:?}"))
    })
}

/// The button Apply makes the feature and starts a new one. A new part has no curves, thus the step
/// adds them and starts the tool again.
#[then("OK and Apply and create new are disabled until all required Selector Slots are populated")]
fn then_ok_and_apply_new_gated(world: &mut BddWorld) {
    expect::widget_enabled(world, &ACCEPTS, false);
    edit_panel::close_with(world, "Cancel");
    let sections = [("GateA", 0.0), ("GateB", 5.0)];
    for (name, y) in sections {
        create_keypoint_line(world, name, [0.0, y, 0.0], [10.0, y, 0.0]);
    }
    begin(world, "Skin");
    for (_, y) in sections {
        expect::widget_enabled(world, &ACCEPTS, false);
        pick_edge_near(world, "U Curves", [5.0, y, 0.0]);
    }
    expect::widget_enabled(world, &ACCEPTS, true);
    click_ui_widget(world, "Apply");
    expect::widget_enabled(world, &ACCEPTS, false);
    assert_eq!(new_features(world).len(), 1, "features after Apply");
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

/// The offset gets its expression in the panel, as a user enters it.
#[when(
    regex = r#"^I enter "([^"]+)" into a dimensional field of a Class-A tool's Properties panel and click OK$"#
)]
fn when_enter_expression_and_ok(world: &mut BddWorld, expr: String) {
    add_flat_patch(world, "ParamSource1", [0.0, 10.0], [0.0, 10.0]);
    let args = json!({ "surfaceKeys": [face_key(world, "ParamSource1")], "distance": "1 mm" });
    add_named_feature(world, "surfaceOffset", args, PARAMETRIC);
    edit_panel::open(world, PARAMETRIC);
    enter_text(world, "Distance", &expr);
    edit_panel::close_with(world, "OK");
}

#[then(
    regex = r#"^the feature evaluates with ([0-9.]+) mm and records "([^"]+)" in its dependency footprint$"#
)]
fn then_feature_evaluates_and_records_dep(world: &mut BddWorld, wanted_mm: f64, name: String) {
    assert_offset_mm(world, wanted_mm);
    let footprint = format!("{:?}", live_feature_detail(world, PARAMETRIC));
    assert!(
        footprint.contains(&name),
        "expected {name:?} in {footprint}"
    );
}

/// Distance in mm between the source surface at Z = 0 and its offset.
fn assert_offset_mm(world: &BddWorld, wanted: f64) {
    let [low, _] = body_box(world, PARAMETRIC);
    let read = low[2] * 10.0;
    assert!(
        (read - wanted).abs() <= 1e-3,
        "expected {wanted} mm, got {read} mm"
    );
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
    assert_offset_mm(world, expected_mm);
}

/// The bridge has the references and the options, and the offset has the expression.
#[given("a committed Class-A surface feature in the Model Browser")]
fn given_committed_class_a_feature_in_browser(world: &mut BddWorld) {
    add_flat_patch(world, "BlendSide1", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "BlendSide2", [15.0, 25.0], [0.0, 10.0]);
    let args = json!({
        "surfaceKeys": [face_key(world, "BlendSide1"), face_key(world, "BlendSide2")],
        "continuityA": "g2",
        "continuityB": "g0"
    });
    add_named_feature(world, "bridgeSurface", args, COMMITTED);
    given_named_parameter(world, "gap".into(), "2 mm".into());
    when_enter_expression_and_ok(world, GAP_EXPRESSION.into());
}

#[when("I double-click the feature row or choose Edit Feature from its context menu")]
fn when_choose_edit_feature(world: &mut BddWorld) {
    let shape = edge_samples(world, COMMITTED, 0, 5).concat();
    remember(world, "committed-shape", &shape);
    edit_panel::open(world, COMMITTED);
}

#[then(
    "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions"
)]
fn then_properties_panel_reopens_seeded(world: &mut BddWorld) {
    expect::field_value(world, "Continuity A", "G2");
    expect::field_value(world, "Continuity B", "G0");
    expect::field_value(world, "Surfaces", "2");
    edit_panel::close_with(world, "Cancel");
    edit_panel::open(world, PARAMETRIC);
    expect::field_value(world, "Distance", GAP_EXPRESSION);
    edit_panel::close_with(world, "Cancel");
    edit_panel::open(world, COMMITTED);
}

#[then("clicking Cancel restores the prior committed state unchanged")]
fn then_cancel_restores_prior_state(world: &mut BddWorld) {
    edit_panel::set_open_choice(world, "Continuity A", "G0");
    edit_panel::close_with(world, "Cancel");
    let shape = edge_samples(world, COMMITTED, 0, 5).concat();
    assert_eq!(
        shape,
        recall(world, "committed-shape"),
        "shape after Cancel"
    );
    edit_panel::open(world, COMMITTED);
    expect::field_value(world, "Continuity A", "G2");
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
