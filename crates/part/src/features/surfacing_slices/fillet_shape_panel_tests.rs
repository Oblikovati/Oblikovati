// SPDX-License-Identifier: GPL-2.0-only
//! The crown and the span rule of a surface fillet, from the panel to the feature and back (#4405).
use crate::{
    feature::{part::PartFeatureDefinition as Definition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
    },
    surfacing::fillets_blends::{CrownMode, FilletCrown, FilletSpans, SurfaceFilletSpec},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

type Values = Vec<(&'static str, PanelValue)>;

fn fillet(part: &mut Fixture, values: Values) -> SurfaceFilletSpec {
    let floor = part.add_surface(0.0, 0.0);
    let wall = part.add_wall();
    let mut all = vec![("surfaces", selected([&floor, &wall])), ("flipNormalB", ON)];
    all.extend(values);
    part.panel(Kind::SurfaceFillet, &all);
    spec(part.last())
}

fn spec(definition: &Definition) -> SurfaceFilletSpec {
    match definition {
        Definition::Surfacing(surface) => match surface.operation() {
            SurfacingOperation::SurfaceFillet { spec } => (**spec).clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn crown(mode: &'static str, field: &'static str, value: &str) -> Values {
    vec![
        ("sectionMode", chosen("Chamfer")),
        ("crownMode", chosen(mode)),
        (field, typed(value)),
    ]
}

fn assert_shown(part: &Fixture, expected: &Values) {
    let shown = super::super::fillet_panel::hydrate_fillet(part.last(), &part.doc);
    for (field, value) in expected {
        assert_eq!(shown.get(*field), Some(value), "{field}");
    }
}

#[test]
fn each_crown_mode_has_its_own_value() {
    let cases = [
        (
            "Proportional",
            "crownFraction",
            "0.1",
            CrownMode::Proportional,
        ),
        ("Absolute", "crownValue", "0.1 cm", CrownMode::Absolute),
    ];
    for (name, field, text, mode) in cases {
        let mut part = fixture();
        let values = crown(name, field, text);
        let made = fillet(&mut part, values);
        assert_eq!(made.crown, FilletCrown { mode, value: 0.1 });
        // Each length that the user types gets a model parameter, and the panel shows its name.
        let shown = match mode {
            CrownMode::Proportional => text,
            CrownMode::Absolute => "d0",
        };
        assert_shown(&part, &crown(name, field, shown));
    }
}

#[test]
fn a_crown_follows_its_parameter() {
    let mut part = fixture();
    part.doc
        .add_user_parameter("bow", "0.1")
        .expect("a parameter");
    let values = crown("Proportional", "crownFraction", "bow");
    fillet(&mut part, values.clone());
    assert_shown(&part, &values);
}

#[test]
fn a_span_rule_is_kept() {
    let rules = [
        ("Maximum", FilletSpans::Maximum(37)),
        ("Exact", FilletSpans::Exact(37)),
    ];
    for (name, spans) in rules {
        let mut part = fixture();
        let values = vec![
            ("explicitControl", ON),
            ("spanRule", chosen(name)),
            ("maxSpans", typed("37")),
        ];
        let made = fillet(&mut part, values.clone());
        assert_eq!(made.spans, spans);
        assert_shown(&part, &values);
    }
}

fn refusal(values: Value) -> String {
    let mut part = fixture();
    let set = |body: String| json!([{ "featureId": body[5..].parse::<u64>().unwrap() }]);
    let (floor, wall) = (part.add_surface(0.0, 0.0), part.add_wall());
    let mut args = json!({ "setA": set(floor), "setB": set(wall),
        "radius": "8 mm", "sectionMode": "circular", "flipNormalB": true });
    for (key, value) in values.as_object().expect("arguments") {
        args[key] = value.clone();
    }
    part.try_add("surfaceFillet", args).unwrap_err().to_string()
}

#[test]
fn a_crown_or_a_span_count_without_an_effect_is_refused() {
    let cases = [
        (json!({ "crownValue": "0.1" }), "g0Chamfer"),
        (json!({ "crownMode": "round" }), "proportional|absolute"),
        (json!({ "maxSpans": 4 }), "maximum|exact"),
        (json!({ "spanRule": "exact" }), "1 to 128"),
    ];
    for (values, expected) in cases {
        let refused = refusal(values);
        assert!(refused.contains(expected), "{expected}: {refused}");
    }
}
