// SPDX-License-Identifier: GPL-2.0-only
//! The report has only values that the feature measured on its result (#4405).
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::METHOD_FEATURES_GET;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// The outputs of a new feature, which `features.get` must give too.
fn outputs(part: &mut Fixture, kind: Kind, values: &[(&str, PanelValue)]) -> Value {
    let added = part.panel(kind, values);
    let id = json!({ "id": added["id"] });
    let read = part.request(METHOD_FEATURES_GET, &id).unwrap();
    assert_eq!(added["outputs"], read["feature"]["outputs"]);
    added["outputs"].clone()
}

#[test]
fn an_alignment_reports_what_it_reached() {
    let mut part = fixture();
    let [fixed, moved] = [(0.0, 0.0), (6.5, 0.5)].map(|(x, z)| part.add_surface(x, z));
    let values = [
        ("surfaces", selected([&fixed, &moved])),
        ("continuity", chosen("G3")),
    ];
    let made = outputs(&mut part, Kind::AlignSurface, &values);
    assert!(made["bodyKey"].is_string(), "{made}");
    let report = &made["surfaceReport"];
    let found = &report["alignment"];
    assert_eq!(
        (&found["requested"], &found["achieved"]),
        (&json!("g3"), &json!("g3"))
    );
    assert!(found["maxG0Gap"].as_f64().unwrap() < 1e-6, "{found}");
    assert!(found["maxG3RateDiff"].is_number(), "{found}");
    assert!(report.get("maxDeviation").is_none(), "{report}");
}

/// The gap of the contract is in cm, and the measurement of the joint is in mm.
#[test]
fn the_gap_of_an_alignment_is_in_cm() {
    let report = crate::surfacing::align_rebuild::surface_align::SurfaceEdgeContinuityReport {
        samples: 1,
        max_position_gap_mm: 5.0,
        max_tangent_angle_deg: 0.0,
        max_curvature_rel_err: 0.0,
        max_curvature_rate_rel_err: 0.0,
    };
    let found = super::achieved_report::alignment_of("g1", &report);
    assert_eq!((found.max_g0_gap, found.achieved.as_str()), (0.5, "none"));
}

#[test]
fn a_rebuild_reports_its_deviation_and_no_alignment() {
    let mut part = fixture();
    let row = |y: f64| json!([[0.0, y, 0.0], [2.0, y, 1.0], [4.0, y, 1.0], [6.0, y, 0.0]]);
    let rows = [row(0.0), row(2.0), row(4.0), row(6.0)];
    let source = part.add("networkSurface", json!({ "uCurves": rows }))["id"].clone();
    let values = [
        ("surfaces", selected([&format!("body:{source}")])),
        ("degreeU", typed("1")),
        ("degreeV", typed("1")),
    ];
    let made = outputs(&mut part, Kind::RebuildSurface, &values);
    let report = &made["surfaceReport"];
    assert!(report["maxDeviation"].as_f64().unwrap() > 0.01, "{report}");
    assert!(report.get("alignment").is_none(), "{report}");
}

#[test]
fn only_a_circular_fillet_reports_a_radius() {
    let mut part = fixture();
    let floor = part.add_surface(0.0, 0.0);
    let wall = part.add_wall();
    let values = |mode: &str| {
        [
            ("surfaces", selected([&floor, &wall])),
            ("radius", typed("8 mm")),
            ("sectionMode", chosen(mode)),
            ("flipNormalB", PanelValue::Toggle(true)),
        ]
    };
    let made = outputs(&mut part, Kind::SurfaceFillet, &values("Circular"));
    let stations = made["surfaceReport"]["radiusStations"].as_array().unwrap();
    assert_eq!(stations.len(), 2, "{made}");
    for (station, position) in stations.iter().zip([0.0, 1.0]) {
        assert_eq!(station["position"], position);
        let radius = station["radius"].as_f64().unwrap();
        assert!((radius - 0.8).abs() < 1e-6, "{station}");
    }
    let chamfer = outputs(&mut part, Kind::SurfaceFillet, &values("Chamfer"));
    assert!(chamfer.is_null(), "{chamfer}");
}
