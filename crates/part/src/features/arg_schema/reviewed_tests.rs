// SPDX-License-Identifier: GPL-2.0-only
//! Each argument of a surface kind has a function in this host, or it is refused (#4405).
use crate::features::{PartFeatureSlice, test_args_fixture::fixture};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The number of arguments of each kind for which somebody decided: the host reads the argument,
/// or the table of the kind limits it. A new argument of the contract changes the number. Then add
/// the function or the limit first, because an argument that the host ignores gives no message.
const REVIEWED: &[(&str, usize)] = &[
    ("fitMeshFace", 4),
    ("repairBodies", 3),
    ("copyObject", 4),
    ("stitch", 8),
    ("boundaryPatch", 9),
    ("ruledSurface", 14),
    ("networkSurface", 13),
    ("fillSurface", 4),
    ("fitSurface", 24),
    ("bridgeSurface", 6),
    ("surfaceOffset", 13),
    ("surfaceFillet", 26),
    ("trim", 15),
    ("extend", 9),
    ("alignSurface", 31),
    ("rebuildSurface", 8),
    ("fairSurface", 10),
    ("cvCurve", 9),
    ("editPointCurve", 10),
    ("blendCurve", 32),
    ("cvSculpt", 6),
    ("deform", 10),
    ("freeformBox", 8),
    ("freeformPlane", 6),
    ("freeformQuadBall", 6),
    ("convertToBaseFeature", 2),
    ("mesh", 2),
    ("freeformCylinder", 10),
    ("freeformSphere", 7),
    ("freeformTorus", 8),
    ("freeformFace", 9),
    ("freeformConvert", 5),
    ("rail", 24),
    ("square", 23),
    ("surfaceRevolve", 11),
    ("surfacePrimitive", 16),
    ("symmetricFillet", 11),
    ("reverseSurfaceUv", 2),
    ("symmetryPlaneAlign", 7),
    ("zeroTransforms", 1),
    ("duplicateObject", 7),
    ("duplicateMirror", 4),
    ("scaleNonProportional", 4),
    ("rotationalScale", 8),
    ("editCurve", 70),
    ("planarizeCurve", 7),
    ("projectCurve", 9),
    ("curveFillet", 15),
    ("detach", 6),
    ("attach", 9),
    ("contourSections", 8),
    ("curveOnSurface", 7),
    ("subdivRevolve", 6),
    ("freeformThicken", 5),
    ("freeformBridge", 5),
    ("freeformMirror", 4),
    ("freeformInsertEdge", 5),
    ("freeformSubdivide", 5),
    ("freeformWeldVertices", 4),
    ("freeformMakeUniform", 1),
    ("keypointCurve", 14),
    ("untrim", 2),
    ("editMesh", 40),
    ("editSubdiv", 43),
];

fn arguments() -> BTreeMap<String, serde_json::Map<String, Value>> {
    let kinds = PartFeatureSlice::addable_kinds().into_iter();
    let arguments = kinds.map(|info| {
        let mut schema = info.schema.0.unwrap();
        let Value::Object(mut properties) = schema["properties"].take() else {
            panic!("{}: no properties", info.kind)
        };
        properties.remove("name");
        (info.kind, properties)
    });
    arguments.collect()
}

#[test]
fn each_argument_of_the_contract_has_a_decision() {
    let arguments = arguments();
    for (kind, count) in REVIEWED {
        let found: Vec<_> = arguments[*kind].keys().collect();
        assert_eq!(found.len(), *count, "{kind}: {found:?}");
    }
}

/// A value that no limit has in its list.
fn unsupported(json_type: &str, limit: &str) -> Value {
    match json_type {
        "boolean" => json!(!limit.contains("true")),
        "integer" => json!(777),
        "number" => json!(777.5),
        "array" => json!(["not-a-value"]),
        "object" => json!({ "field": "not-a-value" }),
        _ => json!("not-a-value"),
    }
}

#[test]
fn a_limited_argument_is_refused_with_its_name_and_its_value() {
    let (mut part, mut tried) = (fixture(), 0);
    for (kind, properties) in arguments() {
        for (key, property) in properties {
            let limit = property["description"].as_str().unwrap_or_default();
            if limit.is_empty() || limit.contains(": ") {
                continue;
            }
            let value = unsupported(property["type"].as_str().unwrap(), limit);
            let error = part.try_add(&kind, json!({ &key: value })).unwrap_err();
            for expected in [format!("{kind}.{key}"), value.to_string()] {
                assert!(error.contains(&expected), "{expected}: {error}");
            }
            tried += 1;
        }
    }
    assert!(tried > 0);
}

/// Before the limit, the curve had a plain snap and the request gave no message.
#[test]
fn a_limited_field_of_an_argument_is_refused() {
    let snap = json!({ "target": {}, "constraint": { "directionType": "normal" } });
    for (kind, key) in [("cvCurve", "startSnap"), ("editPointCurve", "endSnap")] {
        let error = fixture().try_add(kind, json!({ key: snap })).unwrap_err();
        for expected in [&format!("{kind}.{key}.constraint"), "\"normal\""] {
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }
}
