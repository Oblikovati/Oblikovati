// SPDX-License-Identifier: GPL-2.0-only
//! The published schema and the refusal of unknown arguments (#4213, #4215, #4308).
use super::{PartFeatureSlice, test_args_fixture::fixture};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn schemas() -> Vec<(String, Value)> {
    let kinds = PartFeatureSlice::addable_kinds().into_iter();
    kinds
        .map(|info| (info.kind, info.schema.0.unwrap()))
        .collect()
}

#[test]
fn each_kind_publishes_a_closed_schema_with_a_type_for_each_argument() {
    for (kind, schema) in schemas() {
        assert_eq!(schema["type"], "object", "{kind}");
        assert_eq!(schema["additionalProperties"], false, "{kind}");
        let properties = schema["properties"].as_object().unwrap();
        assert!(properties.contains_key("name"), "{kind}");
        for (key, property) in properties {
            assert!(property["type"].is_string(), "{kind} {key}: {property}");
        }
    }
}

#[test]
fn each_kind_refuses_an_unknown_argument_before_all_other_checks() {
    let mut part = fixture();
    let count = part.doc.features().features().len();
    for (kind, schema) in schemas() {
        let error = part
            .try_add(&kind, json!({ "distence": "5 mm" }))
            .unwrap_err();
        assert!(error.contains("\"distence\""), "{kind}: {error}");
        for key in schema["properties"].as_object().unwrap().keys() {
            assert!(error.contains(key.as_str()), "{kind} {key}: {error}");
        }
        let error = part.try_add(&kind, json!([1])).unwrap_err();
        assert!(
            error.contains("an object with arguments"),
            "{kind}: {error}"
        );
    }
    assert_eq!(part.doc.features().features().len(), count);
}

/// The parser of a choice names the values that it knows when it refuses another one.
#[test]
fn a_kind_refuses_a_value_that_is_not_in_its_choice() {
    let base = json!({
        "sketchIndex": 0, "profileIndex": 0, "axisRef": "entity/9", "pitch": "20 mm",
        "revolutions": "1", "depth": "1 mm", "thickness": "1 mm",
    });
    let mut part = fixture();
    part.add_box();
    for (kind, keys) in [
        ("coil", "pitch revolutions axisRef"),
        ("emboss", "depth"),
        ("rib", "thickness"),
    ] {
        let schema = schemas()
            .into_iter()
            .find(|(name, _)| name == kind)
            .unwrap()
            .1;
        let properties = schema["properties"].as_object().unwrap();
        let mut args = json!({ "sketchIndex": 0, "profileIndex": 0 });
        for key in keys.split(' ') {
            args[key] = base[key].clone();
        }
        let choices = properties
            .iter()
            .filter(|(_, property)| property["enum"].is_array());
        for (key, property) in choices {
            part.assert_refused(kind, &args, key, json!("not-a-choice"));
            for value in property["enum"].as_array().unwrap() {
                let mut args = args.clone();
                args[key] = value.clone();
                let error = part
                    .clone_of()
                    .try_add(kind, args)
                    .err()
                    .unwrap_or_default();
                assert!(
                    !error.contains(&format!("{key} {value}")),
                    "{kind}: {error}"
                );
            }
        }
    }
}

#[test]
fn an_argument_has_one_type() {
    use super::arg_schema::{solids, surfaces};
    let tables = [
        &solids::EXTRUDE,
        &solids::HOLE,
        &solids::SPLIT_SOLID,
        &surfaces::RULED_SURFACE,
    ];
    for table in tables {
        let names = table.names();
        let different: BTreeSet<_> = names.iter().collect();
        assert_eq!(different.len(), names.len(), "{names:?}");
    }
}

#[test]
fn a_blank_name_gives_a_name_that_is_free() {
    let mut part = fixture();
    let mut args = json!({ "sketchIndex": 0, "distance": "20 mm", "name": "  " });
    assert_eq!(part.add("extrude", args.clone())["name"], "Extrusion1");
    args["name"] = json!("Block");
    assert_eq!(part.add("extrude", args)["name"], "Block");
}

/// Two functions numbered a surfacing feature, thus the first ball was "FreeformQuadBall11".
#[test]
fn a_surfacing_feature_gets_one_number() {
    let mut part = fixture();
    for expected in ["FreeformQuadBall1", "FreeformQuadBall2"] {
        let ball = part.add("freeformQuadBall", json!({}));
        assert_eq!(ball["name"], expected);
    }
    let points = json!([
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 1.0, 0.0]
    ]);
    let curve = part.add("cvCurve", json!({ "degree": 3, "points": points }));
    assert_eq!(curve["name"], "CvCurve1");
    let base = json!({ "bodyIndex": 0, "name": "BakedForm" });
    assert_eq!(part.add("convertToBaseFeature", base)["name"], "BakedForm");
}

/// The base refuses for its missing surfaces, thus a supported value gives a different message.
#[test]
fn a_contract_value_without_a_function_is_refused_with_the_supported_values() {
    let cases = [
        ("alignSurface", "modify", json!("master"), "slave"),
        ("alignSurface", "lockPositionRow", json!(true), "false"),
        ("alignSurface", "partialEnd", json!(0.75), "1"),
        (
            "alignSurface",
            "alignmentVector",
            json!([0.0, 0.0, 1.0]),
            "no value",
        ),
        ("surfaceFillet", "rangeEnd", json!(0.0), "1"),
        (
            "surfaceFillet",
            "flowControl",
            json!({ "end": "extend" }),
            "free",
        ),
        ("surfaceFillet", "minimumRadius", json!("1 mm"), "no value"),
    ];
    let mut part = fixture();
    for (kind, key, value, supported) in cases {
        let error = part.try_add(kind, json!({ key: value })).unwrap_err();
        for expected in [&format!("{kind}.{key}"), supported, &value.to_string()] {
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }
}

#[test]
fn the_default_of_a_contract_value_without_a_function_is_not_refused() {
    let cases = [
        (
            "alignSurface",
            json!({ "modify": "slave", "partialEnd": 1, "lockTangentRow": false }),
        ),
        (
            "surfaceFillet",
            json!({ "rangeEnd": 1.0, "flowControl": { "start": "free", "end": "" } }),
        ),
    ];
    let mut part = fixture();
    for (kind, args) in cases {
        let error = part.try_add(kind, args).unwrap_err();
        assert!(!error.contains("supported values"), "{kind}: {error}");
    }
}
