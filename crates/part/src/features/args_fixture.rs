// SPDX-License-Identifier: GPL-2.0-only
//! A small part for the tests of the `features.add` arguments.
use super::{PartFeatureKind, PartFeatureSlice, panel_edit::shown_values, selection::face_at};
use crate::{
    document::PartDocument, eval::PartEvaluationService, feature::part::PartFeatureDefinition,
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::PanelValue;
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

impl Fixture {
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
        self.assert_panel_shows_all_inputs();
        reply
    }

    /// The panel of the newest feature makes the same feature again (#4308).
    pub(super) fn assert_panel_shows_all_inputs(&mut self) {
        let id = self.doc.features().features().last().unwrap().id();
        let (slice, shown) = shown_values(&self.doc, id).unwrap();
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
