// SPDX-License-Identifier: GPL-2.0-only
//! The options of the surface offset in a request and in the panel (#4405).

use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    surfacing::advanced_ops::{OffsetMode, OffsetRecipe},
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A flat surface, its API key, and its selection in a panel.
fn part_with_surface() -> (Fixture, String, String) {
    let mut part = fixture();
    let body = part.add_surface(0.0, 0.0);
    let face = part.face([3.0, 3.0, 0.0], [0.0, 0.0, 1.0]);
    let key = face.trim_start_matches("face:").to_owned();
    (part, key, body)
}

/// The options of the newest offset, with sizes in cm without the last digits of a unit conversion.
fn recipe(part: &Fixture) -> OffsetRecipe {
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("{:?}", part.last());
    };
    let SurfacingOperation::SurfaceOffset { mut recipe, .. } = surface.operation().clone() else {
        panic!("{:?}", surface.operation());
    };
    if let Some(OffsetMode::Automatic {
        tolerance,
        min_span,
    }) = &mut recipe.mode
    {
        for size in [tolerance, min_span] {
            *size = (*size * 1e9).round() / 1e9;
        }
    }
    recipe
}

/// The request for an offset of 10 mm with these options.
fn args(surface: &str, options: &Value) -> Value {
    let mut args = json!({ "surfaceKeys": [surface], "distance": "10 mm" });
    for (name, value) in options.as_object().expect("options") {
        args[name] = value.clone();
    }
    args
}

fn automatic(tolerance: f64, min_span: f64) -> Option<OffsetMode> {
    Some(OffsetMode::Automatic {
        tolerance,
        min_span,
    })
}

#[test]
fn a_request_gives_each_mode() {
    let structure = json!({ "explicitControl": true, "degreeU": 5, "spansV": 4 });
    let explicit = OffsetMode::Explicit {
        degrees: [5, 3],
        spans: [1, 4],
    };
    let cases = [
        (json!({}), None),
        (json!({ "offsetMode": "automatic" }), automatic(0.01, 0.01)),
        (
            json!({ "deviationTolerance": "0.5 mm" }),
            automatic(0.05, 0.01),
        ),
        (
            json!({ "offsetMode": "cvOffset" }),
            Some(OffsetMode::CvOffset),
        ),
        (
            json!({ "offsetMode": "original" }),
            Some(OffsetMode::Original),
        ),
        (
            json!({ "offsetMode": "explicit", "structure": structure }),
            Some(explicit),
        ),
    ];
    for (options, mode) in cases {
        let (mut part, surface, _) = part_with_surface();
        part.add("surfaceOffset", args(&surface, &options));
        assert_eq!(recipe(&part).mode, mode, "{options}");
        part.assert_panel_shows_all_inputs();
    }
}

#[test]
fn a_request_gives_the_switches() {
    let (mut part, surface, _) = part_with_surface();
    let options = json!({ "flips": [true], "shrinkToTrim": false, "edgeAccuracy": true });
    part.add("surfaceOffset", args(&surface, &options));
    let wanted = OffsetRecipe {
        mode: None,
        flipped: true,
        full_surface: true,
        edge_accuracy: true,
        corners: None,
    };
    assert_eq!(recipe(&part), wanted);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_value_without_an_effect_or_outside_its_limits_is_refused() {
    let explicit = |structure: Value| json!({ "offsetMode": "explicit", "structure": structure });
    let cases = [
        (json!({ "deviationTolerance": "11 mm" }), "0.0001 to 10 mm"),
        (json!({ "minSpanLength": "0.0005 mm" }), "0.001 to 1000 mm"),
        (
            json!({ "offsetMode": "original", "minSpanLength": "1 mm" }),
            "minSpanLength",
        ),
        (json!({ "structure": { "degreeU": 3 } }), "structure"),
        (explicit(json!({ "degreeU": 12 })), "1 to 11"),
        (explicit(json!({ "bezier": true })), "bezier"),
        (json!({ "flips": [true, false] }), "one side"),
    ];
    for (options, reason) in cases {
        let (mut part, surface, _) = part_with_surface();
        let refusal = part.try_add("surfaceOffset", args(&surface, &options));
        let refusal = refusal.expect_err("a refusal").to_string();
        assert!(refusal.contains(reason), "{options}: {refusal}");
    }
}

#[test]
fn the_panel_gives_an_explicit_structure_and_shows_it() {
    let (mut part, _, surface) = part_with_surface();
    let values = [
        ("surfaces", selected([&surface])),
        ("offsetMode", chosen("Explicit")),
        ("degreeU", typed("5")),
        ("spansV", typed("2")),
        ("flips", PanelValue::Toggle(true)),
    ];
    part.panel(Kind::SurfaceOffset, &values);
    let mode = OffsetMode::Explicit {
        degrees: [5, 3],
        spans: [1, 2],
    };
    assert_eq!(
        (recipe(&part).mode, recipe(&part).flipped),
        (Some(mode), true)
    );
    assert_eq!(part.shown("offsetMode"), chosen("Explicit"));
}

#[test]
fn the_sizes_of_a_new_panel_are_those_of_the_contract() {
    let (mut part, _, surface) = part_with_surface();
    part.panel(Kind::SurfaceOffset, &[("surfaces", selected([&surface]))]);
    assert_eq!(recipe(&part).mode, automatic(0.01, 0.01));
}

#[test]
fn an_edit_of_the_mode_does_not_keep_the_sizes_of_the_mode_before() {
    let (mut part, surface, _) = part_with_surface();
    let sizes = json!({ "deviationTolerance": "1 mm" });
    let made = part.add("surfaceOffset", args(&surface, &sizes));
    let edit = json!({ "id": made["id"], "args": { "offsetMode": "original" } });
    part.request(METHOD_FEATURES_EDIT, &edit).expect("an edit");
    assert_eq!(recipe(&part).mode, Some(OffsetMode::Original));
}

#[test]
fn the_panel_shows_only_the_fields_of_the_mode() {
    let shown = |mode: &str| {
        let values = [("offsetMode".to_owned(), chosen(mode))].into();
        ["minSpanLength", "degreeU", "distance"].map(|field| super::is_shown(field, &values))
    };
    assert_eq!(shown("Automatic"), [true, false, true]);
    assert_eq!(shown("Explicit"), [false, true, true]);
    assert_eq!(shown("CV Offset"), [false, false, true]);
}

/// A flat surface has an exact offset, and the poles of an arch do not move onto its offset.
#[test]
fn the_edit_panel_shows_the_achieved_deviation() {
    let rows = |z: f64| {
        json!([
            [[0.0, 0.0, 0.0], [5.0, 0.0, z], [10.0, 0.0, 0.0]],
            [[0.0, 9.0, 0.0], [5.0, 9.0, z], [10.0, 9.0, 0.0]]
        ])
    };
    let shown = [0.0, 4.0].map(|z| {
        let mut part = fixture();
        let base = part.add("networkSurface", json!({ "uCurves": rows(z) }));
        let values = [
            ("surfaces", selected([&format!("body:{}", base["id"])])),
            ("offsetMode", chosen("CV Offset")),
        ];
        part.panel(Kind::SurfaceOffset, &values);
        let PanelValue::Text(text) = part.shown("achievedDeviation") else {
            panic!("a text");
        };
        let (number, unit) = text.split_once(' ').expect("a length");
        assert_eq!(unit, "mm");
        number.parse::<f64>().expect("a number")
    });
    assert!(shown[0] < 1e-6 && shown[1] > 0.1, "{shown:?} mm");
}
