// SPDX-License-Identifier: GPL-2.0-only
//! A dimension reads the model as it is now, and says when its edge is gone (#4399).
use super::{DrawingCommandSlice as Slice, followed_dimensions::followed_dimensions};
use crate::models::DrawingModels;
use crate::{model::DrawingDocument, projection_tests::add_box};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use serde_json::{Value, json};

const TOL: f64 = 1e-6;

/// A part with one extrusion that can get another height or draft angle, and its drawing.
pub(super) struct Bench {
    part: PartDocument,
    service: PartEvaluationService,
    feature: u64,
    pub(super) drawing: DrawingDocument,
}

impl Bench {
    /// A block 4 x 3 x 2 cm. Its front view is at (100, 100) mm with the scale 2:1.
    pub(super) fn block() -> Self {
        let mut part = PartDocument::new(DocumentId::new(901).unwrap(), "Block");
        let mut service = PartEvaluationService::new();
        let feature = add_box(&mut part, &mut service, 10, [0., 0., 0., 4., 3., 2.]);
        Self::with_view(part, service, feature, "front")
    }

    /// A disc with the radius 1 cm and the height 1 cm, seen from above.
    pub(super) fn disc() -> Self {
        let mut part = PartDocument::new(DocumentId::new(902).unwrap(), "Disc");
        let mut service = PartEvaluationService::new();
        let feature = add_disc(&mut part, &mut service);
        Self::with_view(part, service, feature, "top")
    }

    fn with_view(
        part: PartDocument,
        service: PartEvaluationService,
        feature: u64,
        orientation: &str,
    ) -> Self {
        let drawing = DrawingDocument::new();
        let mut bench = Self {
            part,
            service,
            feature,
            drawing,
        };
        let model = json!({"fullDocumentName": "part.opd"});
        bench.call(METHOD_DRAWING_SET_MODEL_REFERENCE, model);
        let view = json!({
            "name": "View", "orientation": orientation, "scale": 2.0,
            "centerXmm": 100.0, "centerYmm": 100.0, "style": "hiddenLine"
        });
        bench.call(METHOD_DRAWING_VIEWS_ADD_BASE, view);
        bench
    }

    pub(super) fn model(&mut self) -> EvaluatedPart {
        self.service.evaluate(&mut self.part).unwrap()
    }

    pub(super) fn send(&mut self, method: &str, args: Value) -> Result<Value, String> {
        let model = self.model();
        let reply =
            Slice::dispatch_wire(&mut self.drawing, Some(&model), method, &args.to_string());
        let reply = reply.map_err(|cause| cause.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    }

    pub(super) fn call(&mut self, method: &str, args: Value) -> Value {
        self.send(method, args).unwrap()
    }

    /// Give the extrusion another height in centimetres and another draft in degrees.
    pub(super) fn edit_feature(&mut self, height: f64, draft: f64) {
        let scalar = |index: usize, value: f64| json!({"index": index, "value": value.to_string()});
        let edit = json!({"id": self.feature, "scalars": [scalar(0, height), scalar(1, draft)]});
        let (part, service) = (&mut self.part, &mut self.service);
        PartFeatureSlice::dispatch_wire(part, service, METHOD_FEATURES_EDIT, &edit.to_string())
            .unwrap();
    }

    fn listed(&mut self, field: &str) -> f64 {
        let list = self.call(METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
        list["dimensions"][0][field].as_f64().unwrap()
    }
}

fn add_disc(part: &mut PartDocument, service: &mut PartEvaluationService) -> u64 {
    let plane = SketchPlane::new(
        [0.; 3],
        [1., 0., 0.],
        [0., 1., 0.],
        SketchPlaneOptions::default(),
    );
    let recipe = json!({
        "version": 5, "lines": [], "arcs": [], "constraints": [], "construction_curves": [],
        "centerlines": [], "dimension_placements": [], "entity_order": [1, 2],
        "points": [{"id": 1, "position": [0., 0.]}],
        "circles": [{"id": 2, "center": 1, "radius": 1.0}]
    });
    let sketch = Sketch2D::from_recipe(&serde_json::from_value(recipe).unwrap()).unwrap();
    part.add_sketch("Disc", plane.unwrap(), sketch).unwrap();
    let extrude = json!({"kind": "extrude", "args": {"sketchIndex": 0, "distance": 1.0}});
    let reply =
        PartFeatureSlice::dispatch_wire(part, service, METHOD_FEATURES_ADD, &extrude.to_string());
    serde_json::from_str::<FeatureInfo>(&reply.unwrap())
        .unwrap()
        .id
}

fn height_of_the_block() -> Value {
    // The right side of the block: x = 100 + 40 mm, y = 100 -+ 20 mm.
    json!({"viewName": "View", "type": "vertical", "x1": 140., "y1": 80., "x2": 140., "y2": 120.})
}

#[test]
fn a_height_follows_the_model() {
    let mut bench = Bench::block();
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height_of_the_block());
    assert!((bench.listed("valueMm") - 20.).abs() < TOL);
    bench.edit_feature(3.5, 0.);
    assert!((bench.listed("valueMm") - 35.).abs() < TOL);
    let model = bench.model();
    let now =
        followed_dimensions(&bench.drawing, 0, &DrawingModels::of_part(Some(&model))).remove(0);
    assert!(now.lost.is_none());
    // The view keeps its centre on the sheet, thus the two ends move away from it.
    let ends = [
        now.dimension.anchor_start_mm[1],
        now.dimension.anchor_end_mm[1],
    ];
    assert!(
        (ends[0] - 65.).abs() < TOL && (ends[1] - 135.).abs() < TOL,
        "{ends:?}"
    );
}

#[test]
fn a_break_makes_the_picture_shorter_and_not_the_value() {
    let mut bench = Bench::block();
    let gap = json!({
        "name": "Break1", "parentView": "View", "orientation": "vertical",
        "gapStartMm": -10., "gapEndMm": 10.
    });
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height_of_the_block());
    bench.call(METHOD_DRAWING_VIEWS_ADD_BREAK, gap);
    assert!((bench.listed("valueMm") - 20.).abs() < TOL);
    let model = bench.model();
    let now =
        followed_dimensions(&bench.drawing, 0, &DrawingModels::of_part(Some(&model))).remove(0);
    let length = now.dimension.anchor_end_mm[1] - now.dimension.anchor_start_mm[1];
    assert!(length < 40. - TOL, "{length}");
}

#[test]
fn a_dimension_without_its_edge_keeps_its_value_and_says_so() {
    let mut bench = Bench::block();
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height_of_the_block());
    let other = Bench::disc().model();
    for part in [Some(&other), None] {
        let now = followed_dimensions(&bench.drawing, 0, &DrawingModels::of_part(part)).remove(0);
        assert!(now.lost.is_some());
        assert!((now.dimension.model_value_mm - 20.).abs() < TOL);
    }
}

#[test]
fn a_position_beside_the_model_stays_on_the_sheet() {
    let mut bench = Bench::block();
    let beside = json!({
        "viewName": "View", "type": "horizontal", "x1": 10., "y1": 10., "x2": 30., "y2": 10.
    });
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, beside);
    bench.edit_feature(3.5, 0.);
    assert!((bench.listed("valueMm") - 10.).abs() < TOL);
}

fn radial(kind: &str) -> Value {
    json!({"viewName": "View", "type": kind, "pickXmm": 119., "pickYmm": 100.})
}

#[test]
fn a_radius_and_a_diameter_measure_the_circle_and_not_the_view() {
    for (kind, size, text) in [("radius", 1., "R10.00"), ("diameter", 2., "Ø20.00")] {
        let mut bench = Bench::disc();
        let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, radial(kind));
        assert_eq!(added["dimension"]["type"], kind);
        assert_eq!(added["dimension"]["text"], text);
        // The first circle under the pick is the upper one, and the draft changes only that one.
        bench.edit_feature(1., 10.);
        let change = (bench.listed("valueMm") - 10. * size).abs();
        assert!(
            (change - 10. * size * 10_f64.to_radians().tan()).abs() < TOL,
            "{change}"
        );
    }
}

#[test]
fn a_radius_needs_a_circle() {
    let mut bench = Bench::block();
    let refused = bench.send(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, radial("radius"));
    assert!(
        refused
            .unwrap_err()
            .contains("a circle near [119.0, 100.0], found none")
    );
    let refused = bench.send(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, radial("chord"));
    assert!(
        refused
            .unwrap_err()
            .contains("radius|diameter, got \"chord\"")
    );
}

#[test]
fn an_angle_follows_the_model() {
    let mut bench = Bench::block();
    let corner = json!({"viewName": "View", "x1": 100., "y1": 80., "x2": 140., "y2": 100.});
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, corner);
    assert!((bench.listed("valueDeg") - 90.).abs() < TOL);
    bench.edit_feature(2., 10.);
    let change = (bench.listed("valueDeg") - 90.).abs();
    assert!((change - 10.).abs() < TOL, "{change}");
}

#[test]
fn the_anchors_are_in_the_saved_document() {
    let mut bench = Bench::block();
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height_of_the_block());
    let saved = serde_yaml_ng::to_string(bench.drawing.recipe()).unwrap();
    let read: crate::model::DrawingRecipe = serde_yaml_ng::from_str(&saved).unwrap();
    assert_eq!(&read, bench.drawing.recipe());
    assert!(saved.contains("edgeKey"));
}
