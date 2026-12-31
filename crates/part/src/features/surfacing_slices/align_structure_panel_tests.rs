// SPDX-License-Identifier: GPL-2.0-only
//! Explicit Control of Align Surface through its panel and its arguments (#4405).
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::featureargs::KIND_ALIGN_SURFACE;
use serde_json::{Value, json};

fn part() -> (Fixture, [String; 2]) {
    let mut part = fixture();
    let fixed = part.add_surface(0.0, 0.0);
    let moved = part.add_surface(6.5, 0.5);
    (part, [fixed, moved])
}

fn achieved(made: &Value) -> Value {
    made["outputs"]["surfaceReport"]["alignment"]["achieved"].clone()
}

#[test]
fn the_panel_keeps_the_degree_and_the_spans() {
    let (mut part, [fixed, moved]) = part();
    let made = part.panel(
        Kind::AlignSurface,
        &[
            ("surfaces", selected([&moved, &fixed])),
            ("continuity", chosen("G3")),
            ("explicitControl", ON),
            ("explicitDegree", typed("5")),
            ("explicitSpans", typed("2")),
        ],
    );
    assert_eq!(achieved(&made), "g3", "{made}");
    assert_eq!(part.shown("explicitControl"), ON);
    assert_eq!(part.shown("explicitDegree"), typed("5"));
    assert_eq!(part.shown("explicitSpans"), typed("2"));
}

/// The contract permits a degree to 9 (#4405).
#[test]
fn the_degrees_to_the_contract_limit_reach_the_continuity() {
    for degree in [8, 9] {
        let (mut part, [fixed, moved]) = part();
        let made = part.panel(
            Kind::AlignSurface,
            &[
                ("surfaces", selected([&moved, &fixed])),
                ("continuity", chosen("G3")),
                ("explicitControl", ON),
                ("explicitDegree", typed(&degree.to_string())),
                ("explicitSpans", typed("2")),
            ],
        );
        assert_eq!(achieved(&made), "g3", "degree {degree}: {made}");
    }
    let (mut part, [fixed, moved]) = part();
    let id = |body: &str| -> u64 { body.strip_prefix("body:").unwrap().parse().unwrap() };
    let args = json!({ "masterFeatureId": id(&fixed), "slaveFeatureId": id(&moved),
        "continuity": "g3", "explicitDegree": 10, "explicitSpans": 1 });
    let refused = format!("{:?}", part.try_add(KIND_ALIGN_SURFACE, args));
    assert!(refused.contains("expected 1 to 9"), "{refused}");
}

#[test]
fn a_structure_with_too_few_rows_is_refused_and_an_automatic_one_is_not() {
    let (mut part, [fixed, moved]) = part();
    let id = |body: &str| -> u64 { body.strip_prefix("body:").unwrap().parse().unwrap() };
    let base = json!({
        "masterFeatureId": id(&fixed), "slaveFeatureId": id(&moved), "continuity": "g3",
    });
    part.assert_refused(KIND_ALIGN_SURFACE, &base, "explicitDegree", json!(-1));
    let mut few = base.clone();
    few["explicitDegree"] = json!(2);
    few["explicitSpans"] = json!(1);
    let answer = part.try_add(KIND_ALIGN_SURFACE, few);
    let text = format!("{answer:?}");
    assert!(text.contains("Not enough rows"), "{text}");
    let (mut part, _) = self::part();
    part.add(KIND_ALIGN_SURFACE, base);
    assert_eq!(part.shown("explicitControl"), OFF);
}
