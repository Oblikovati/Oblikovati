// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry Plane Align through its panel and its `features.add` arguments (#4405).
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, OFF, chosen, fixture, selected, typed},
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_api::wire::featureargs::KIND_SYMMETRY_PLANE_ALIGN;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A part with a surface that starts 0.1 cm from the plane YZ and rises away from it.
fn part() -> (Fixture, String) {
    let mut part = fixture();
    let row = |y: f64| [0.1, 2.0, 4.0, 6.0].map(|x: f64| [x, y, 0.3 * x]);
    let rows = [0.0, 2.0, 4.0, 6.0].map(row);
    let made = part.add("networkSurface", json!({ "uCurves": rows }));
    (part, format!("body:{}", made["id"]))
}

fn alignment(made: &Value) -> Value {
    made["outputs"]["surfaceReport"]["alignment"].clone()
}

#[test]
fn the_panel_aligns_the_nearest_side_and_shows_the_result() {
    let (mut part, surface) = part();
    let values = [
        ("target", selected([&surface])),
        ("planeRef", selected(["origin/plane/yz"])),
        ("continuity", chosen("G2")),
    ];
    let made = part.panel(Kind::SymmetryPlaneAlign, &values);
    let report = alignment(&made);
    assert_eq!(
        [&report["requested"], &report["achieved"]],
        ["g2", "g2"],
        "{made}"
    );
    assert_eq!(report["usedEdgeKey"], "uMin");
    assert_eq!(part.shown("edgeKey"), chosen("Nearest"));
    assert_eq!(part.body_count(), 1);
    assert!(part.edges().iter().any(|(_, at)| at[0].abs() < 1e-9)); // tol:display
}

#[test]
fn without_a_projection_the_gap_stays_and_the_report_shows_it() {
    let (mut part, surface) = part();
    let values = [
        ("target", selected([&surface])),
        ("planeRef", selected(["origin/plane/yz"])),
        ("edgeKey", chosen("UMin")),
        ("projectForPosition", OFF),
        ("tangentScale", typed("1.5")),
    ];
    let made = part.panel(Kind::SymmetryPlaneAlign, &values);
    let report = alignment(&made);
    // The gap is between the surface and its image.
    let gap = report["maxG0Gap"].as_f64().unwrap();
    assert!((gap - 0.2).abs() < 1e-6, "{report}"); // tol:display
    assert!(report["maxG1AngleDeg"].as_f64().unwrap() < 1e-5, "{report}"); // tol:display
    assert_eq!(report["achieved"], "none");
}

#[test]
fn the_plane_of_the_part_is_the_default() {
    let (mut part, surface) = part();
    let mut state = part.doc.symmetry_state();
    state.work_plane_ref = "origin/plane/yz".into();
    part.doc.set_symmetry_state(state);
    let made = part.panel(
        Kind::SymmetryPlaneAlign,
        &[("target", selected([&surface]))],
    );
    let report = alignment(&made);
    assert_eq!(report["requested"], "g1", "{made}");
    assert_eq!(report["maxG0Gap"], 0.0, "{made}");
    assert!(report["maxG1AngleDeg"].as_f64().unwrap() < 1e-5, "{report}"); // tol:display
    assert_eq!(part.shown("planeRef"), selected(["origin/plane/yz"]));
}

#[test]
fn a_wrong_argument_is_refused() {
    let (mut part, surface) = part();
    let feature: u64 = surface.strip_prefix("body:").unwrap().parse().unwrap();
    let base = json!({ "target": { "featureId": feature }, "planeRef": "origin/plane/yz" });
    let kind = KIND_SYMMETRY_PLANE_ALIGN;
    part.assert_refused(kind, &base, "tangentScale", json!("0"));
    part.assert_refused(kind, &base, "planeRef", json!("plane/999"));
    part.assert_refused(kind, &base, "edgeKey", json!("left"));
    part.assert_refused(kind, &base, "curveEnd", json!("start"));
    let mut position = base;
    position["continuity"] = json!("g0");
    part.assert_refused(kind, &position, "projectForPosition", json!(false));
}

/// A part with a curve that ends 0.1 cm from the plane YZ. Its start is far away.
fn part_with_curve() -> (Fixture, u64) {
    let mut part = fixture();
    let points = ["6,0,1", "4,1,0.5", "2,2,0.4", "0.1,3,0"];
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let id = part.doc.features().features().last().unwrap().id().0;
    (part, id)
}

fn aligned_curve(part: &Fixture) -> NurbsCurve3D {
    let PartFeatureDefinition::Surfacing(made) = part.last() else {
        panic!("{:?}", part.last())
    };
    let aligned = made.operation().mirror_aligned_curve();
    aligned.expect("an aligned curve").unwrap().0
}

#[test]
fn the_panel_aligns_the_nearest_end_of_a_curve() {
    let (mut part, curve) = part_with_curve();
    let item = selected([&format!("feature:{curve}")]);
    let values = [
        ("curve", item),
        ("planeRef", selected(["origin/plane/yz"])),
        ("continuity", chosen("G2")),
    ];
    let made = part.panel(Kind::SymmetryPlaneAlign, &values);
    let report = alignment(&made);
    assert_eq!(report["achieved"], "g2", "{made}");
    assert_eq!(report["usedCurveEnd"], "end");
    assert!(report.get("usedEdgeKey").is_none(), "{report}");
    assert!(matches!(part.shown("curve"), PanelValue::Selection(items) if items.len() == 1));
    assert_eq!(part.shown("curveEnd"), chosen("Nearest"));
    let points = aligned_curve(&part).control_points;
    assert_eq!(points[0], [6.0, 0.0, 1.0]);
    assert_eq!(points[3], [0.0, 3.0, 0.0]);
}

#[test]
fn the_alignment_keeps_the_selected_end() {
    let (mut part, curve) = part_with_curve();
    let args = json!({
        "target": { "featureId": curve }, "planeRef": "origin/plane/yz", "curveEnd": "start",
    });
    let made = part.add(KIND_SYMMETRY_PLANE_ALIGN, args);
    assert_eq!(alignment(&made)["usedCurveEnd"], "start");
    assert_eq!(part.shown("curveEnd"), chosen("Start"));
    let PartFeatureDefinition::Surfacing(kept) = part.last() else {
        panic!("{:?}", part.last())
    };
    let SurfacingOperation::SymmetryAlignCurve { base_curve, .. } = kept.operation() else {
        panic!("{:?}", kept.operation())
    };
    assert_eq!(base_curve.control_points[0], [6.0, 0.0, 1.0]);
    assert_eq!(aligned_curve(&part).control_points[0], [0.0, 0.0, 1.0]);
}

#[test]
fn an_argument_of_a_surface_is_refused_for_a_curve() {
    let (mut part, curve) = part_with_curve();
    let kind = KIND_SYMMETRY_PLANE_ALIGN;
    let base = json!({ "target": { "featureId": curve }, "planeRef": "origin/plane/yz" });
    part.assert_refused(kind, &base, "edgeKey", json!("uMin"));
    part.assert_refused(kind, &base, "curveEnd", json!("middle"));
}

#[test]
fn an_edge_of_a_surface_is_not_a_curve() {
    let (mut part, _) = part();
    let edge = part.edges().remove(0).0;
    let base = json!({ "target": {}, "planeRef": "origin/plane/yz" });
    let target = json!({ "referenceKey": edge });
    part.assert_refused(KIND_SYMMETRY_PLANE_ALIGN, &base, "target", target);
}
