// SPDX-License-Identifier: GPL-2.0-only
//! A small part for the tests of the `features.add` arguments.
use super::PartFeatureSlice;
use crate::{
    document::PartDocument, eval::PartEvaluationService, feature::part::PartFeatureDefinition,
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

pub(super) struct Fixture {
    pub(super) doc: PartDocument,
    pub(super) eval: PartEvaluationService,
}

pub(super) const AXIS: &str = "entity/9";

/// One sketch with a square profile, and a construction line (entity 9) beside it.
pub(super) fn fixture() -> Fixture {
    let mut sketch = Sketch2D::default();
    let corners = [[1.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0]];
    for (id, corner) in (1..).zip(corners) {
        sketch.add_point(SketchEntityId(id), corner).unwrap();
    }
    for (id, [start, end]) in (5..).zip([[1, 2], [2, 3], [3, 4], [4, 1]]) {
        let ends = [SketchEntityId(start), SketchEntityId(end)];
        sketch.add_line(SketchEntityId(id), ends).unwrap();
    }
    sketch.add_point(SketchEntityId(10), [0.0, 0.0]).unwrap();
    sketch.add_point(SketchEntityId(11), [0.0, 1.0]).unwrap();
    let axis = [SketchEntityId(10), SketchEntityId(11)];
    sketch.add_line(SketchEntityId(9), axis).unwrap();
    sketch
        .set_curve_construction(&[SketchEntityId(9)], true)
        .unwrap();
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Arguments");
    doc.add_sketch("Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    Fixture {
        doc,
        eval: PartEvaluationService::new(),
    }
}

impl Fixture {
    pub(super) fn try_add(&mut self, kind: &str, args: Value) -> Result<Value, String> {
        let request = json!({ "kind": kind, "args": args }).to_string();
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        let reply = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_ADD, &request);
        let reply = reply.map_err(|cause| cause.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    }

    pub(super) fn add(&mut self, kind: &str, args: Value) -> Value {
        let reply = self.try_add(kind, args).expect(kind);
        assert_eq!(reply["healthy"], true, "{reply}");
        reply
    }

    pub(super) fn last(&self) -> &PartFeatureDefinition {
        self.doc.features().features().last().unwrap().definition()
    }

    pub(super) fn assert_refused(&mut self, kind: &str, base: &Value, key: &str, value: Value) {
        let mut args = base.clone();
        args[key] = value;
        let error = self.try_add(kind, args).expect_err(key);
        assert!(error.contains(key), "{key}: {error}");
    }

    /// Add a box from (1, 0, 0) to (2, 1, 2) cm.
    pub(super) fn add_box(&mut self) {
        self.add("extrude", json!({ "sketchIndex": 0, "distance": "20 mm" }));
    }

    pub(super) fn volume(&mut self) -> f64 {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let bodies = part.all_body_volumes().unwrap();
        bodies.iter().map(|(_, _, volume)| volume).sum()
    }

    pub(super) fn assert_volume(&mut self, expected: f64) {
        let volume = self.volume();
        assert!((volume - expected).abs() < 1e-4, "{volume} != {expected}");
    }
}
