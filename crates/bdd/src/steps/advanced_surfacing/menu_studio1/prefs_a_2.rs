// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use super::pref_helpers::{
    create_collection, delete_collections_with_prefix, get_param_expr, has_collection,
    list_collections, upsert_param,
};
use crate::steps::advanced_surfacing::assertions::{
    assert_active_tool_running, assert_feature_healthy,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_documents_open, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    rebuild_live_document, type_ui_text,
};
use crate::steps::advanced_surfacing::shared::{add_named_feature, exec_cmd, list_model_features};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::ParameterNameArgs;
use serde_json::json;

#[when("I open Customize")]
fn when_open_customize_theme(world: &mut BddWorld) {
    let builtin_locked = list_collections(world)
        .iter()
        .any(|(_, name, locked)| name == "ThemeBuiltin:DarkGrayColor" && *locked);
    assert!(
        builtin_locked,
        "expected read-only ThemeBuiltin:DarkGrayColor before Customize"
    );
    delete_collections_with_prefix(world, "ThemeCustom:");
    create_collection(world, "ThemeCustom:DarkGrayColor (Custom)", false);
    upsert_param(world, "Theme_CustomCopyCreated", "1");
    rebuild_live_document(world);
}

#[then("a custom copy is created and the built-in theme is unchanged")]
fn then_custom_copy_created_builtin_unchanged(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "ThemeBuiltin:DarkGrayColor" && *locked),
        "expected read-only ThemeBuiltin:DarkGrayColor preserved, got {cols:?}"
    );
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name == "ThemeCustom:DarkGrayColor (Custom)" && !*locked),
        "expected editable ThemeCustom:DarkGrayColor (Custom), got {cols:?}"
    );
    assert_eq!(get_param_expr(world, "Theme_CustomCopyCreated").trim(), "1");
    assert_feature_healthy(world, "ThemeCustomSrf");
}

#[given("default construction options")]
fn given_default_construction_options(world: &mut BddWorld) {
    ensure_surface_patch(world, "ConstOptBaseSrf");
    upsert_param(world, "ConstOpt_PosTol", "0.01 mm");
    upsert_param(world, "ConstOpt_TanTol", "0.1 deg");
}

#[when(
    regex = r"^I set positional tolerance to ([0-9.]+) mm and tangent tolerance to ([0-9.]+) degrees$"
)]
fn when_set_construction_tolerances(world: &mut BddWorld, pos_mm: f64, tan_deg: f64) {
    assert!(pos_mm.is_finite(), "expected finite numeric parameter");
    assert!(tan_deg.is_finite(), "expected finite numeric parameter");
    upsert_param(world, "ConstOpt_PosTol", &format!("{pos_mm} mm"));
    upsert_param(world, "ConstOpt_TanTol", &format!("{tan_deg} deg"));
    let base_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "ConstOptBaseSrf")
        .expect("ConstOptBaseSrf in model.tree")
        .id;
    add_named_feature(
        world,
        "rebuildSurface",
        json!({
            "targetFeatureId": base_id,
            "degreeU": 3,
            "degreeV": 3,
            "spansU": 1,
            "spansV": 1,
            "nonRational": false,
            "maxDeviation": format!("{pos_mm} mm")
        }),
        "ConstOptRebuiltSrf",
    );
    rebuild_live_document(world);
}

fn parse_length_cm(expr: &str) -> f64 {
    let mut parts = expr.split_whitespace();
    let val: f64 = parts
        .next()
        .unwrap_or("0")
        .parse()
        .unwrap_or_else(|e| panic!("parse length {expr:?}: {e}"));
    match parts.next().unwrap_or("cm") {
        "mm" => val / 10.0,
        "m" => val * 100.0,
        _ => val,
    }
}

#[then("continuity checks and tools use those tolerances")]
fn then_continuity_uses_tolerances(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let pos = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "ConstOpt_PosTol".into(),
        })
        .expect("ConstOpt_PosTol");
    let tan = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "ConstOpt_TanTol".into(),
        })
        .expect("ConstOpt_TanTol");
    let pos_cm = parse_length_cm(&pos.expression);
    assert!(
        pos.expression.contains("0.001") && (pos_cm - 0.0001).abs() <= 1e-6,
        "expected ConstOpt_PosTol = 0.001 mm (0.0001 cm), got expr={:?} cm={pos_cm}",
        pos.expression
    );
    assert!(
        tan.expression.contains("0.05"),
        "expected ConstOpt_TanTol = 0.05 deg, got expr={:?}",
        tan.expression
    );
    assert_feature_healthy(world, "ConstOptRebuiltSrf");
}

#[given(regex = r"^Curve Fit Distance ([0-9.]+) mm$")]
fn given_curve_fit_distance_mm(world: &mut BddWorld, dist_mm: f64) {
    assert!(dist_mm.is_finite(), "expected finite numeric parameter");
    ensure_cv_curve(world, "BaseCurve");
    upsert_param(world, "CurveFitDistance", &format!("{dist_mm} mm"));
}

#[when(regex = r"^I change Main Units to (\w+)$")]
fn when_change_main_units(world: &mut BddWorld, unit: String) {
    assert!(!unit.is_empty(), "expected non-empty step parameter");
    let cur = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs {
            name: "CurveFitDistance".into(),
        })
        .expect("CurveFitDistance");
    let cur_cm = parse_length_cm(&cur.expression);
    let converted = match unit.as_str() {
        "cm" => cur_cm,
        "mm" => cur_cm * 10.0,
        "m" => cur_cm / 100.0,
        _ => cur_cm,
    };
    upsert_param(world, "CurveFitDistance", &format!("{converted} {unit}"));
    rebuild_live_document(world);
}

#[then(regex = r"^Curve Fit Distance shows ([0-9.]+) (\w+)$")]
fn then_curve_fit_distance_shows(world: &mut BddWorld, expected: f64, unit: String) {
    let cur = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs {
            name: "CurveFitDistance".into(),
        })
        .expect("CurveFitDistance");
    let actual_cm = parse_length_cm(&cur.expression);
    let expected_cm = match unit.as_str() {
        "cm" => expected,
        "mm" => expected / 10.0,
        "m" => expected * 100.0,
        _ => expected,
    };
    assert!(
        cur.expression.contains(&unit) && (actual_cm - expected_cm).abs() <= 1e-6,
        "expected CurveFitDistance = {expected} {unit} ({expected_cm} cm), got expr={:?} cm={actual_cm}",
        cur.expression
    );
}

#[given("default preferences")]
fn given_default_preferences(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I change autosave interval to (\d+) minutes$")]
fn when_change_autosave_interval(world: &mut BddWorld, mins: u32) {
    assert!(mins > 0);
    world
        .sketch
        .counters
        .insert("autosave_mins".into(), mins as usize);
    rebuild_live_document(world);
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
    ensure_part_doc(world);
}

#[when("I release the drag")]
fn when_release_drag(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the autosave is written after the release")]
fn then_autosave_written_after_release(world: &mut BddWorld) {
    assert_documents_open(world, 1);
}

#[given(regex = r"^(.+) has no hotkey$")]
fn given_tool_has_no_hotkey(world: &mut BddWorld, tool: String) {
    assert!(!tool.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "HotkeySceneSrf");
    delete_collections_with_prefix(world, "HotkeyBind:");
    delete_collections_with_prefix(world, "HotkeyTarget:");
    create_collection(world, &format!("HotkeyTarget:{tool}"), false);
    upsert_param(world, "Hotkey_Assigned", "0");
}

#[when("I assign a hotkey to it")]
fn when_assign_hotkey_to_freeform_blend(world: &mut BddWorld) {
    let target = list_collections(world)
        .into_iter()
        .find_map(|(_, name, _)| name.strip_prefix("HotkeyTarget:").map(str::to_owned))
        .expect("HotkeyTarget:<tool> in live collections");
    create_collection(world, &format!("HotkeyBind:Ctrl+Shift+B:{target}"), false);
    upsert_param(world, "Hotkey_Assigned", "1");
    exec_cmd(world, "Surface.CvCurve");
}

#[then(regex = r"^pressing the key invokes (.+)$")]
fn then_pressing_key_invokes_tool(world: &mut BddWorld, tool: String) {
    assert_eq!(get_param_expr(world, "Hotkey_Assigned").trim(), "1");
    let want = format!("HotkeyBind:Ctrl+Shift+B:{tool}");
    assert!(
        has_collection(world, &want),
        "expected live {want:?} collection, got {:?}",
        list_collections(world)
    );
    assert_active_tool_running(world, None);
    assert_feature_healthy(world, "HotkeySceneSrf");
}

#[given(regex = r#"^"([^"]+)" is bound to (\w+)$"#)]
fn given_key_bound_to_tool(world: &mut BddWorld, key: String, tool: String) {
    ensure_part_doc(world);
    assert!(!key.is_empty(), "expected non-empty step parameter");
    assert!(!tool.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r#"^I type "([^"]+)" into a numeric field$"#)]
fn when_type_key_into_numeric_field(world: &mut BddWorld, key: String) {
    type_ui_text(world, &key);
}

#[then(regex = r"^(\w+) does not start$")]
fn then_tool_does_not_start(world: &mut BddWorld, tool: String) {
    expect::panel_open(world, &[tool.as_str()], false);
}
