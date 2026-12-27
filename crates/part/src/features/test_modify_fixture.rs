// SPDX-License-Identifier: GPL-2.0-only
//! A rod and a drilled block for the tests of the Modify features (#4424).
use super::test_args_fixture::{Fixture, fixture};
use crate::{features::PartFeatureSlice, kernel::body_queries::hex_key};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use serde_json::{Value, json};

pub(super) const TOP: [f64; 3] = [1.5, 0.5, 2.0];
pub(super) const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// A rod with a diameter of 10 mm and a length of 30 mm.
pub(super) fn rod() -> Fixture {
    let mut part = fixture();
    let mut circle = Sketch2D::default();
    let center = SketchEntityId(101);
    circle.add_point(center, [0.0, 0.0]).unwrap();
    circle.add_circle(SketchEntityId(102), center, 0.5).unwrap();
    let sketch = part.doc.add_sketch("Rod", SketchPlane::xy(), circle);
    let sketch = sketch.unwrap().0;
    part.add(
        "extrude",
        json!({ "sketchIndex": part.position(sketch), "distance": "30 mm" }),
    );
    part
}

/// The box of 10 x 10 x 20 mm with a through hole of 6 mm.
pub(super) fn drilled_box() -> Fixture {
    let mut part = fixture();
    part.add_box();
    let top = part.face(TOP, UP);
    let face = top.trim_start_matches("face:");
    part.add("hole", json!({ "faceRef": face, "diameter": "6 mm" }));
    part
}

/// The box, and the key of its top face.
pub(super) fn block() -> (Fixture, String) {
    let mut part = fixture();
    part.add_box();
    let top = part.face(TOP, UP);
    (part, top.trim_start_matches("face:").to_owned())
}

/// Add a sketch in the plane `z` with a line for each pair of points; gives its number.
///
/// Its points have the numbers from `first`, and its lines the numbers from `first + 50`.
pub(super) fn add_lines(part: &mut Fixture, first: u64, z: f64, lines: &[[[f64; 2]; 2]]) -> u64 {
    let mut sketch = Sketch2D::default();
    for (number, ends) in (0..).zip(lines) {
        let ids = [0, 1].map(|end| SketchEntityId(first + 2 * number + end));
        for (id, at) in ids.into_iter().zip(ends) {
            sketch.add_point(id, *at).unwrap();
        }
        let line = SketchEntityId(first + 50 + number);
        sketch.add_line(line, ids).unwrap();
    }
    let options = SketchPlaneOptions::default();
    let plane = SketchPlane::new([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], options);
    let added = part.doc.add_sketch("Lines", plane.unwrap(), sketch);
    added.unwrap().0
}

impl Fixture {
    /// The key of the only cylindrical or conical face.
    pub(super) fn round_face(&mut self) -> String {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let (scope, guid) = (part.scope(), part.document_guid());
        let mut found = Vec::new();
        for (_, body) in part.evaluation().ordered_body_slots() {
            let mut keys = body.face_reference_keys(scope, guid).unwrap();
            keys.retain(|key| {
                let info = body.threadable_face_info(scope, guid, key);
                info.unwrap().is_some()
            });
            found.extend(keys);
        }
        assert_eq!(found.len(), 1);
        hex_key(&found[0])
    }

    /// Edit the newest feature; gives its detail.
    pub(super) fn edit_last(&mut self, change: Value) -> Result<Value, String> {
        let id = self.doc.features().features().last().unwrap().id();
        let mut request = change;
        request["id"] = json!(id.0);
        let request = request.to_string();
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        let reply = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &request);
        let reply = reply.map_err(|cause| cause.to_string())?;
        let mut reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["feature"].get("health"), None, "{reply}");
        Ok(reply["feature"].take())
    }
}
