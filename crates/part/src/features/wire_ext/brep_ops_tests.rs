// SPDX-License-Identifier: GPL-2.0-only
//! Wire tests for `brep.stitch` and `brep.splitFaces` (Oblikovati.API v0.171.0).
use crate::{document::PartDocument, eval::PartEvaluationService, features::wire::dispatch_wire};
use oblikovati_api::wire::{
    METHOD_BREP_CREATE_PRIMITIVE, METHOD_BREP_LIST, METHOD_BREP_SPLIT_FACES, METHOD_BREP_STITCH,
    METHOD_FEATURES_ADD,
};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

struct WirePart {
    doc: PartDocument,
    eval: PartEvaluationService,
}

impl WirePart {
    /// A part with one 2 cm cube as document body 0 and as transient handle 1.
    fn with_cube() -> Self {
        let mut part = Self {
            doc: PartDocument::new(DocumentId::new(1).unwrap(), "BrepOps"),
            eval: PartEvaluationService::new(),
        };
        let cube = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
        part.call(METHOD_BREP_CREATE_PRIMITIVE, &cube).unwrap();
        let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": 1}});
        part.call(METHOD_FEATURES_ADD, &base).unwrap();
        part
    }

    fn call(&mut self, method: &str, request: &Value) -> Result<Value, String> {
        dispatch_wire(&mut self.doc, &mut self.eval, method, &request.to_string())
            .map(|reply| serde_json::from_str(&reply).unwrap())
            .map_err(|e| e.to_string())
    }
}

#[test]
fn split_faces_accepts_a_document_body_and_a_transient_tool() {
    let mut part = WirePart::with_cube();
    let tool = json!({"kind": "block", "min": [-1, -1, 1], "max": [3, 3, 4]});
    let tool = part.call(METHOD_BREP_CREATE_PRIMITIVE, &tool).unwrap()["handle"].clone();
    let request = json!({"target": {"bodyIndex": 0}, "toolBodies": [{"handle": tool}]});
    let split = part.call(METHOD_BREP_SPLIT_FACES, &request).unwrap();
    assert_eq!(split["stats"]["faces"], 10);
    let keys = split["splitFaceKeys"].as_array().unwrap();
    assert_eq!(keys.len(), 8);
    // The document body has named faces, so the sub-faces keep that lineage.
    assert!(
        keys.iter()
            .all(|key| !key.as_str().unwrap().starts_with("face:"))
    );
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": split["handle"]}});
    part.call(METHOD_FEATURES_ADD, &base).unwrap();
}

#[test]
fn refusals_name_the_method_and_the_body_reference() {
    let mut part = WirePart::with_cube();
    let cases = [
        (json!({"sources": [{"handle": 1}]}), "sources count 1"),
        (
            json!({"sources": [{"handle": 1}, {"handle": 42}]}),
            "sources[1]",
        ),
        (
            json!({"sources": [{"handle": 1, "bodyIndex": 0}]}),
            "exactly one",
        ),
        (json!({"sources": [{"bodyIndex": 7}]}), "bodyIndex 7"),
        (json!({"sources": [{}]}), "exactly one"),
    ];
    for (request, expected) in cases {
        let error = part.call(METHOD_BREP_STITCH, &request).unwrap_err();
        assert!(error.contains(METHOD_BREP_STITCH), "{error}");
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    }
    let handles = part.call(METHOD_BREP_LIST, &json!({})).unwrap();
    assert_eq!(
        handles["handles"],
        json!([1]),
        "a refusal must adopt no body"
    );
}
