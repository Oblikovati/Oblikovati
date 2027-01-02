// SPDX-License-Identifier: GPL-2.0-only
//! A small part for the tests of the `features.add` arguments.
use super::{
    PartFeatureKind, PartFeatureSlice,
    panel_edit::{linked_values, shown_values},
    selection::face_at,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::part::PartFeatureDefinition,
    kernel::{NamedSolid, body_queries::hex_key},
    surfacing::primary_surfaces::coons::COONS_CORNER_TOLERANCE,
};
use oblikovati_api::wire::{EDGE_EVAL_POINT, METHOD_BREP_CREATE_PRIMITIVE, METHOD_FEATURES_ADD};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

pub(crate) struct Fixture {
    pub(crate) doc: PartDocument,
    pub(crate) eval: PartEvaluationService,
}

pub(super) const AXIS: &str = "entity/9";

/// One sketch with a square profile, and a construction line (entity 9) beside it.
pub(crate) fn fixture() -> Fixture {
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

pub(super) fn selected<const N: usize>(items: [&str; N]) -> PanelValue {
    PanelValue::Selection(items.map(str::to_owned).to_vec())
}

pub(super) fn typed(text: &str) -> PanelValue {
    PanelValue::Expression(text.into())
}

pub(super) fn chosen(choice: &str) -> PanelValue {
    PanelValue::Choice(choice.into())
}

pub(super) const ON: PanelValue = PanelValue::Toggle(true);
pub(super) const OFF: PanelValue = PanelValue::Toggle(false);

/// The identity that the reference of a new work feature has: 7 for "plane/7".
pub(super) fn identity_in(reply: &Value) -> u64 {
    let reference = reply["ref"].as_str().expect("a reference");
    let (_, identity) = reference.rsplit_once('/').expect("kind/identity");
    identity.parse().expect("a number")
}

impl Fixture {
    /// The API index of a sketch that a test knows by its identity.
    pub(super) fn position(&self, sketch: u64) -> i64 {
        let sketch = oblikovati_sketch::DocumentSketchId(sketch);
        self.doc.sketches().wire_index(sketch).unwrap()
    }

    /// Commit a panel that has these values and the defaults of the other fields.
    pub(super) fn try_panel(
        &mut self,
        kind: PartFeatureKind,
        values: &[(&str, PanelValue)],
    ) -> Result<Value, String> {
        let values = values.iter().map(|(id, v)| ((*id).to_owned(), v.clone()));
        let slice = PartFeatureSlice::new(kind);
        let reply = slice.create_from_panel(&mut self.doc, &mut self.eval, &values.collect());
        let reply = reply.map_err(|cause| cause.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    }

    pub(super) fn panel(&mut self, kind: PartFeatureKind, values: &[(&str, PanelValue)]) -> Value {
        let reply = self.try_panel(kind, values).unwrap();
        // A base feature has no inputs, thus its panel has nothing to show.
        if !matches!(self.last(), PartFeatureDefinition::NonParametricBase(_)) {
            self.assert_panel_shows_all_inputs();
        }
        reply
    }

    /// The value that the panel of the newest feature shows in a field.
    pub(super) fn shown(&self, field: &str) -> PanelValue {
        let id = self.doc.features().features().last().unwrap().id();
        let (_, shown) = shown_values(&self.doc, id).unwrap();
        shown[field].clone()
    }

    /// The panel of the newest feature makes the same feature again (#4308).
    pub(super) fn assert_panel_shows_all_inputs(&mut self) {
        let id = self.doc.features().features().last().unwrap().id();
        let (slice, shown) = linked_values(&self.doc, id).unwrap();
        let complete = slice.require_complete(&self.doc, &mut self.eval, id, &shown);
        complete.unwrap_or_else(|cause| panic!("{cause}: {shown:?}"));
    }

    pub(super) fn assert_panel_refused(
        &mut self,
        kind: PartFeatureKind,
        values: &[(&str, PanelValue)],
        reason: &str,
    ) {
        let error = self.try_panel(kind, values).expect_err(reason);
        assert!(error.contains(reason), "{reason}: {error}");
    }

    /// The panel reference of the face with this center and normal.
    pub(super) fn face(&mut self, centroid: [f64; 3], normal: [f64; 3]) -> String {
        let selector = json!({ "centroid": centroid, "normal": normal });
        let selector = serde_json::from_value(selector).unwrap();
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let key = face_at(&part, &selector, "test").unwrap();
        format!("face:{}", crate::kernel::body_queries::hex_key(&key))
    }

    pub(super) fn request(&mut self, method: &str, body: &Value) -> Result<Value, String> {
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &body.to_string());
        let reply = reply.map_err(|cause| cause.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    }

    pub(super) fn try_add(&mut self, kind: &str, args: Value) -> Result<Value, String> {
        self.request(METHOD_FEATURES_ADD, &json!({ "kind": kind, "args": args }))
    }

    pub(crate) fn add(&mut self, kind: &str, args: Value) -> Value {
        let reply = self.try_add(kind, args).expect(kind);
        assert_eq!(reply["healthy"], true, "{reply}");
        reply
    }

    /// Add a solid that no sketch made, from the arguments of `brep.createPrimitive`.
    pub(super) fn add_primitive(&mut self, shape: &Value) {
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        let request = shape.to_string();
        let reply =
            PartFeatureSlice::dispatch_wire(doc, eval, METHOD_BREP_CREATE_PRIMITIVE, &request);
        let reply: Value = serde_json::from_str(&reply.unwrap()).unwrap();
        let base = json!({ "bodyHandle": reply["handle"] });
        self.add("nonParametricBaseFeature", base);
    }

    /// A flat 6 x 6 cm surface with its first corner at `x`, `z`; gives its body selector.
    pub(super) fn add_surface(&mut self, x: f64, z: f64) -> String {
        let row = |y: f64| json!([[x, y, z], [x + 2.0, y, z], [x + 4.0, y, z], [x + 6.0, y, z]]);
        let rows = [row(0.0), row(2.0), row(4.0), row(6.0)];
        self.add("networkSurface", json!({ "uCurves": rows }));
        format!(
            "body:{}",
            self.doc.features().features().last().unwrap().id().0
        )
    }

    /// A vertical surface on the x = 0 side of the surface of `add_surface(0.0, 0.0)`.
    pub(super) fn add_wall(&mut self) -> String {
        let row = |y: f64| json!([[0.0, y, 0.0], [0.0, y, 2.0], [0.0, y, 4.0], [0.0, y, 6.0]]);
        let rows = [row(0.0), row(2.0), row(4.0), row(6.0)];
        let wall = self.add("networkSurface", json!({ "uCurves": rows }));
        format!("body:{}", wall["id"])
    }

    /// The key and the middle point of each edge.
    pub(super) fn edges(&mut self) -> Vec<(String, [f64; 3])> {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let (scope, guid) = (part.scope(), part.document_guid());
        let middle = |solid: &NamedSolid, raw: &[u8]| {
            let key = hex_key(raw);
            let found = solid.body_edge_evaluate(scope, guid, &key, EDGE_EVAL_POINT, &[]);
            let point = found.unwrap().points.unwrap();
            (key, [point[0], point[1], point[2]])
        };
        let mut edges = Vec::new();
        for (_, solid) in part.evaluation().ordered_body_slots() {
            let keys = solid.edge_reference_keys(scope, guid).unwrap();
            edges.extend(keys.iter().map(|raw| middle(solid, raw)));
        }
        edges
    }

    /// The key of the edge with this middle point.
    pub(super) fn edge(&mut self, middle: [f64; 3]) -> String {
        let edges = self.edges();
        let is_there = |point: &[f64; 3]| {
            point
                .iter()
                .zip(middle)
                .all(|(a, b)| (a - b).abs() < COONS_CORNER_TOLERANCE)
        };
        let found = edges.iter().find(|(_, point)| is_there(point));
        found
            .unwrap_or_else(|| panic!("{middle:?} is not in {edges:?}"))
            .0
            .clone()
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

    /// The same part, for a request that must not change this one.
    pub(super) fn clone_of(&self) -> Self {
        Self {
            doc: self.doc.clone(),
            eval: PartEvaluationService::new(),
        }
    }

    /// Add a box from (1, 0, 0) to (2, 1, 2) cm.
    pub(crate) fn add_box(&mut self) {
        self.add("extrude", json!({ "sketchIndex": 0, "distance": "20 mm" }));
    }

    pub(super) fn volume(&mut self) -> f64 {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let bodies = part.all_body_volumes().unwrap();
        bodies.iter().map(|(_, _, volume)| volume).sum()
    }

    pub(super) fn body_count(&mut self) -> usize {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        part.all_body_volumes().unwrap().len()
    }

    pub(super) fn assert_volume(&mut self, expected: f64) {
        let volume = self.volume();
        assert!((volume - expected).abs() < 1e-4, "{volume} != {expected}");
    }
}

#[path = "topology_name_tests.rs"]
pub(crate) mod topology_name_tests;

#[path = "rename_replay_tests.rs"]
mod rename_replay_tests;
