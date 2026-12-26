// SPDX-License-Identifier: GPL-2.0-only
//! `features.add` uses each argument that it accepts, and refuses the others by name (#4308).
use super::{
    PartFeatureSlice,
    test_args_fixture::{AXIS, fixture},
};
use crate::feature::{
    part::PartFeatureDefinition, sketch_coil::CoilMethod, sketch_revolve::SketchRevolveDirection,
};
use serde_json::{Value, json};

fn revolve_args() -> Value {
    json!({ "sketchIndex": 0, "profileIndex": 0, "axisRef": AXIS, "angle": "90 deg" })
}

#[test]
fn a_revolve_uses_its_direction_and_its_second_angle() {
    let mut part = fixture();
    let mut args = revolve_args();
    args["direction"] = json!("negative");
    part.add("revolve", args.clone());
    let PartFeatureDefinition::SketchRevolve(revolve) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(revolve.direction(), SketchRevolveDirection::Negative);
    args["angle2"] = json!("30 deg");
    part.add("revolve", args);
    let PartFeatureDefinition::SketchRevolve(revolve) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(revolve.direction(), SketchRevolveDirection::Asymmetric);
}

#[test]
fn a_revolve_refuses_what_it_cannot_make() {
    let mut part = fixture();
    let base = revolve_args();
    let cases = [
        ("extent", json!("to-next")),
        ("toFace", json!("origin/plane/xy")),
        ("axisRef", json!("origin/axis/y")),
        ("angle", json!("361 deg")),
        ("angle", json!("0 deg")),
        ("angle2", json!("-10 deg")),
        ("direction", json!("up")),
        ("operation", json!("subtract")),
        ("operation", json!("cut")),
    ];
    for (key, value) in cases {
        part.assert_refused("revolve", &base, key, value);
    }
    assert!(
        part.eval
            .evaluate(&mut part.doc)
            .unwrap()
            .health()
            .is_empty()
    );
}

#[test]
fn features_without_a_name_get_different_names() {
    let mut part = fixture();
    let first = part.add("revolve", revolve_args());
    let second = part.add("revolve", revolve_args());
    assert_eq!(first["name"], "Revolution1");
    assert_eq!(second["feature"], "Revolution2");
    assert_eq!(second["bodies"], 2);
}

#[test]
fn a_pattern_needs_a_source_that_only_one_feature_can_be() {
    let mut part = fixture();
    let mut named = revolve_args();
    named["name"] = json!("Ring");
    part.add("revolve", named.clone());
    part.add("revolve", named);
    let base = json!({ "sourceFeatures": ["Ring"], "count": 2 });
    for value in [json!(["Ring"]), json!(["Gone"]), json!([]), json!([99])] {
        part.assert_refused("patternCircular", &base, "sourceFeatures", value);
    }
}

#[test]
fn a_pattern_refuses_the_options_that_the_engine_does_not_have() {
    let mut part = fixture();
    part.add("revolve", revolve_args());
    let base = json!({ "sourceFeatures": ["Revolution1"], "count": 2, "countX": 2 });
    let circular = [
        ("countExpr", json!("n")),
        ("computeType", json!("adjust")),
        ("spacingType", json!("loose")),
        ("axisDir", json!([0.0, 1.0])),
        ("suppressedElements", json!([-1])),
        ("count", json!(-3)),
    ];
    for (key, value) in circular {
        let name = if key == "countExpr" { "count" } else { key };
        let mut args = base.clone();
        args[key] = value;
        let error = part.try_add("patternCircular", args).expect_err(key);
        assert!(error.contains(name), "{key}: {error}");
    }
    part.assert_refused("patternRectangular", &base, "stepX", json!(null));
}

#[test]
fn a_coil_takes_its_size_from_two_values() {
    let mut part = fixture();
    let base = json!({ "sketchIndex": 0, "profileIndex": 0, "axisRef": AXIS });
    let sizes = [
        (["pitch", "revolutions"], CoilMethod::PitchAndRevolution),
        (["revolutions", "height"], CoilMethod::RevolutionAndHeight),
        (["pitch", "height"], CoilMethod::PitchAndHeight),
    ];
    for (keys, method) in sizes {
        let mut args = base.clone();
        for key in keys {
            args[key] = json!(if key == "revolutions" { "2" } else { "30 mm" });
        }
        part.add("coil", args);
        let PartFeatureDefinition::SketchCoil(coil) = part.last() else {
            panic!("{:?}", part.last());
        };
        assert_eq!(coil.method(), method);
    }
    assert!(
        part.try_add("coil", base)
            .unwrap_err()
            .contains("exactly two")
    );
}

#[test]
fn a_coil_refuses_values_that_it_cannot_use() {
    let mut part = fixture();
    let base = json!({
        "sketchIndex": 0, "profileIndex": 0, "axisRef": AXIS,
        "pitch": "20 mm", "revolutions": "2"
    });
    let cases = [
        ("pitch", json!("-1 mm")),
        ("revolutions", json!("0")),
        ("revolutions", json!("2 mm")),
        ("taper", json!("90 deg")),
        ("handedness", json!("both")),
        ("type", json!("conical")),
        ("direction", json!("up")),
        ("flipDirection", json!("yes")),
        ("startFlatAngle", json!("-5 deg")),
        ("axisRef", json!("entity/top")),
    ];
    for (key, value) in cases {
        part.assert_refused("coil", &base, key, value);
    }
    let mut spiral = base;
    spiral["type"] = json!("spiral");
    part.assert_refused("coil", &spiral, "taper", json!("5 deg"));
}

#[test]
fn a_sweep_refuses_the_forms_without_an_engine() {
    let mut part = fixture();
    let base = json!({
        "sketchIndex": 0, "profileIndex": 0, "pathSketchIndex": 0, "pathIndex": 0
    });
    let cases = [
        ("definitionType", json!("pathAndGuideRail")),
        ("railSketchIndex", json!(1)),
        ("pathPoints", json!([[0.0, 0.0, 0.0]])),
        ("parallel", json!(true)),
        ("orientation", json!("sideways")),
        ("pathSketchIndex", json!(40)),
    ];
    for (key, value) in cases {
        part.assert_refused("sweep", &base, key, value);
    }
}

#[test]
fn the_list_of_kinds_and_the_error_for_an_unknown_kind_agree() {
    let kinds = PartFeatureSlice::addable_kinds();
    let error = fixture().try_add("widget", json!({})).unwrap_err();
    for info in kinds {
        assert!(error.contains(&info.kind), "{}: {error}", info.kind);
        assert!(!info.summary.is_empty(), "{}", info.kind);
    }
}
