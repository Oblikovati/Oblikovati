// SPDX-License-Identifier: GPL-2.0-only
//! Align Surface when the two surfaces change, through its panel and its arguments (#4405).
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::featureargs::KIND_ALIGN_SURFACE;
use serde_json::{Value, json};

/// Two level surfaces. The first one ends at x = 6 cm, and the other one starts at 6.5 cm, 0.5 cm
/// higher.
fn part() -> (Fixture, [String; 2]) {
    let mut part = fixture();
    let fixed = part.add_surface(0.0, 0.0);
    let moved = part.add_surface(6.5, 0.5);
    (part, [fixed, moved])
}

fn has_edge(part: &mut Fixture, middle: [f64; 3]) -> bool {
    let near = |a: &[f64; 3]| a.iter().zip(middle).all(|(a, b)| (a - b).abs() < 1e-6); // tol:display
    part.edges().iter().any(|(_, at)| near(at))
}

fn alignment(made: &Value) -> Value {
    made["outputs"]["surfaceReport"]["alignment"].clone()
}

#[test]
fn both_surfaces_take_the_places_of_their_sources() {
    for (intersection, edge) in [("Fixed", [6.0, 3.0, 0.0]), ("Free", [6.25, 3.0, 0.25])] {
        let (mut part, [fixed, moved]) = part();
        let made = part.panel(
            Kind::AlignSurface,
            &[
                ("surfaces", selected([&fixed, &moved])),
                ("continuity", chosen("G1")),
                ("modify", chosen("Both")),
                ("intersection", chosen(intersection)),
            ],
        );
        assert_eq!(part.body_count(), 2, "{intersection}");
        assert!(
            has_edge(&mut part, edge),
            "{intersection}: {:?}",
            part.edges()
        );
        assert_eq!(alignment(&made)["achieved"], "g1", "{made}");
        assert_eq!(part.shown("modify"), chosen("Both"));
        assert_eq!(part.shown("intersection"), chosen(intersection));
    }
}

#[test]
fn the_influence_moves_the_two_edges_to_the_middle_of_the_gap() {
    let (mut part, [fixed, moved]) = part();
    let made = part.panel(
        Kind::AlignSurface,
        &[
            ("surfaces", selected([&fixed, &moved])),
            ("continuity", chosen("G0")),
            ("positionInfluence", typed("1")),
        ],
    );
    assert_eq!(part.body_count(), 2);
    assert!(has_edge(&mut part, [6.25, 3.0, 0.25]), "{:?}", part.edges());
    let gap = alignment(&made)["maxG0Gap"].as_f64().unwrap();
    assert!(gap < 1e-9, "{made}"); // tol:display
    assert_eq!(part.shown("positionInfluence"), typed("1"));
}

#[test]
fn a_locked_tangent_and_two_changed_surfaces_do_not_agree() {
    let (mut part, [fixed, moved]) = part();
    let values = [
        ("surfaces", selected([&fixed, &moved])),
        ("modify", chosen("Both")),
        ("lockTangent", ON),
    ];
    part.assert_panel_refused(Kind::AlignSurface, &values, "lockTangentRow");
}

#[test]
fn an_argument_without_an_effect_is_refused() {
    let (mut part, [fixed, moved]) = part();
    let id = |body: &str| -> u64 { body.strip_prefix("body:").unwrap().parse().unwrap() };
    let base = json!({
        "masterFeatureId": id(&fixed), "slaveFeatureId": id(&moved), "continuity": "g1",
    });
    let kind = KIND_ALIGN_SURFACE;
    part.assert_refused(kind, &base, "intersection", json!("free"));
    part.assert_refused(kind, &base, "positionInfluence", json!("0.5"));
    part.assert_refused(kind, &base, "positionInfluence", json!("1.5"));
    let mut both = base;
    both["modify"] = json!("both");
    part.assert_refused(kind, &both, "lockTangentRow", json!(true));
}
