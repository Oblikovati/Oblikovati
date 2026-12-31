// SPDX-License-Identifier: GPL-2.0-only
//! Curve on Surface through its panel and its `features.add` arguments, and as a trim tool (#4405).
use super::{COMMAND, SURFACE_CURVE_SPEC};
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::featureargs::KIND_CURVE_ON_SURFACE as KIND;
use oblikovati_command_core::{PanelValue, SelectorKind};
use serde_json::{Value, json};

/// Places on the flat surface of the fixture; the third one is the middle of the closed curve.
const MIDDLE: [f64; 3] = [5.0, 5.0, 0.0];
const LOOP: [&str; 4] = ["1,1,0", "5,1,0", "5,5,0", "1,5,0"];

fn draw(part: &mut Fixture, surface: &str, more: &[(&str, PanelValue)]) -> Value {
    let mut values = vec![
        ("surface", selected([surface])),
        (SelectorKind::SURFACE_POINTS, selected(LOOP)),
    ];
    values.extend(more.iter().cloned());
    part.panel(Kind::CurveOnSurface, &values)
}

fn state(reply: &Value) -> &Value {
    &reply["outputs"]["surfaceReport"]["curveOnSurface"]
}

fn report_of(part: &mut Fixture, id: &Value) -> Value {
    part.request("features.get", &json!({ "id": id })).unwrap()
}

fn trim(part: &mut Fixture) -> Result<Value, String> {
    let tool = part.edge(MIDDLE);
    let face = part.face([3.0, 3.0, 0.0], [0.0, 0.0, 1.0]);
    let args = json!({ "toolRef": tool, "trimMode": "keepInside",
        "targetFaceKey": face.trim_start_matches("face:") });
    part.try_add("trim", args)
}

#[test]
fn the_panel_gives_the_values_back() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let more = [
        ("degree", typed("2")),
        ("mode", chosen("Control Points")),
        ("closed", ON),
        ("visual", ON),
    ];
    let reply = draw(&mut part, &surface, &more);
    assert_eq!(state(&reply)["usage"], "visual");
    assert_eq!(state(&reply)["visible"], true);
    assert!(state(&reply)["maxDistance"].as_f64().unwrap() < 1e-5);
    assert_eq!(part.shown("mode"), chosen("Control Points"));
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_trim_reports_that_it_uses_the_curve() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let made = draw(&mut part, &surface, &[("closed", ON)]);
    assert_eq!(state(&made)["usedByTrim"], false);
    trim(&mut part).unwrap();
    let report = report_of(&mut part, &made["id"]);
    assert_eq!(state(&report["feature"])["usedByTrim"], true, "{report}");
}

#[test]
fn a_curve_is_unused_until_a_trim_reads_it() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let made = draw(&mut part, &surface, &[("closed", ON)]);
    let unused = part.doc.unused_surface_curves();
    assert_eq!(unused.len(), 1);
    assert_eq!(Some(unused[0].0), made["id"].as_u64());
    trim(&mut part).unwrap();
    assert!(part.doc.unused_surface_curves().is_empty());
}

#[test]
fn a_visual_curve_cannot_trim() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let made = draw(&mut part, &surface, &[("closed", ON), ("visual", ON)]);
    let error = trim(&mut part).unwrap_err();
    assert!(error.contains("visual curve cannot trim"), "{error}");
    let tool = format!("edge:{}", part.edge(MIDDLE));
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let refused = |item: String| part.doc.trim_tool_refusal(&evaluated, &[item]);
    assert!(refused(tool).unwrap().contains("visual"));
    assert!(refused(format!("feature:{}", made["id"])).is_some());
    assert!(refused(surface.clone()).is_none());
}

#[test]
fn wrong_arguments_are_refused_with_their_name() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let face = part.face([3.0, 3.0, 0.0], [0.0, 0.0, 1.0]);
    let surface = json!({ "referenceKey": face.trim_start_matches("face:") });
    let base = json!({ "surface": surface, "uvPoints": [[0.1, 0.1], [0.9, 0.8]] });
    for (key, value) in [
        ("degree", json!(8)),
        ("mode", json!("spline")),
        ("usage", json!("hidden")),
        ("points", json!([[1, 1, 0], [2, 2, 0]])),
        ("uvPoints", json!([[0.5, 0.5]])),
    ] {
        part.assert_refused(KIND, &base, key, value);
    }
    let above = json!({ "surface": base["surface"], "points": [[1, 1, 2], [2, 2, 0]] });
    let error = part.try_add(KIND, above).unwrap_err();
    assert!(error.contains("a point on the surface"), "{error}");
    part.add(KIND, base);
    assert_eq!(COMMAND, SURFACE_CURVE_SPEC.meta.command_id);
}
