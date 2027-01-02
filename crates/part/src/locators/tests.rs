// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    codec::PartCodec, document::PartDocument, eval::PartEvaluationService,
    features::PartFeatureSlice,
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

const DISTANCE: &str = "Inspect.MeasureDistance";
pub(crate) const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

pub(crate) struct Model {
    pub(crate) doc: PartDocument,
    pub(crate) eval: PartEvaluationService,
}

impl Model {
    pub(crate) fn with(kind: &str, args: &Value) -> Self {
        let mut model = Self {
            doc: PartDocument::new(DocumentId::new(1).unwrap(), "Measured"),
            eval: PartEvaluationService::new(),
        };
        model.add(kind, args);
        model
    }

    pub(super) fn call(&mut self, method: &str, request: &Value) {
        self.ask(method, request).unwrap();
    }

    /// The reply to a request, or the text of its refusal.
    pub(super) fn ask(&mut self, method: &str, request: &Value) -> Result<Value, String> {
        let request = request.to_string();
        let reply =
            PartFeatureSlice::dispatch_wire(&mut self.doc, &mut self.eval, method, &request);
        let reply = reply.map_err(|cause| cause.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    }

    pub(super) fn body_key(&mut self, index: usize) -> String {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        crate::kernel::body_queries::hex_key(&evaluated.live_body_keys().unwrap()[index])
    }

    pub(crate) fn add(&mut self, kind: &str, args: &Value) {
        self.call(METHOD_FEATURES_ADD, &json!({ "kind": kind, "args": args }));
    }

    pub(super) fn edit(&mut self, args: &Value) {
        let id = self.doc.features().features().last().unwrap().id().0;
        self.call(METHOD_FEATURES_EDIT, &json!({ "id": id, "args": args }));
    }

    /// Click each place from above.
    pub(super) fn clicks(
        &mut self,
        command: &str,
        places: &[[f64; 2]],
    ) -> Result<Vec<String>, String> {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let pick = |(index, [x, y]): (usize, &[f64; 2])| {
            let line = [[*x, *y, 10.0], DOWN];
            let sight = (line, [([0.0, 100.0], false)].as_slice(), [0.05, 0.0]);
            let found = evaluated.pick_locator_anchor(&self.doc, (command, index, &[]), sight);
            let found = found.map_err(|cause| cause.to_string())?;
            found.ok_or_else(|| format!("nothing at {x}, {y}"))
        };
        places.iter().enumerate().map(pick).collect()
    }

    pub(super) fn measure(
        &mut self,
        command: &str,
        places: &[[f64; 2]],
        options: &[(String, PanelValue)],
    ) -> u64 {
        let anchors = self.clicks(command, places).unwrap();
        self.doc
            .add_locator(command, &anchors, options, DOWN)
            .unwrap()
    }

    pub(super) fn shown(&mut self) -> pick::ShownLocator {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        evaluated.shown_locators(&self.doc).remove(0)
    }

    pub(super) fn text(&mut self) -> String {
        let shown = self.shown();
        assert_eq!(shown.problem, None);
        shown.labels[0].1.clone()
    }

    pub(super) fn reopen(&mut self) {
        let saved = PartCodec::save_opd(&self.doc).unwrap();
        self.doc = PartCodec::load_opd(&saved).unwrap();
        self.eval = PartEvaluationService::new();
    }
}

pub(super) fn line(end: [f64; 3]) -> Value {
    json!({ "shape": "line", "points": [[0, 0, 0], end] })
}

fn arc(radius: f64) -> Value {
    json!({ "shape": "arc", "points": [[radius, 0, 0], [0, radius, 0], [-radius, 0, 0]] })
}

pub(crate) fn flat_surface() -> Value {
    let row = |y: f64| [0.0, 5.0, 10.0].map(|along| [along, y, 0.0]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

#[test]
fn a_distance_follows_its_points_and_a_file_keeps_it() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    model.measure(DISTANCE, &[[0.0, 0.0], [5.0, 0.0]], &[]);
    assert_eq!(model.text(), "50 mm");
    model.reopen();
    assert_eq!(model.text(), "50 mm");
    model.edit(&line([7.0, 0.0, 0.0]));
    assert_eq!(model.text(), "70 mm");
}

#[test]
fn a_projected_distance_keeps_its_view_and_its_prefix() {
    let mut model = Model::with("keypointCurve", &line([3.0, 0.0, 4.0]));
    let options = [
        ("mode".to_owned(), PanelValue::Choice("Projected".into())),
        ("prefix".to_owned(), PanelValue::Toggle(true)),
    ];
    model.measure(DISTANCE, &[[0.0, 0.0], [3.0, 0.0]], &options);
    model.reopen();
    assert_eq!(model.text(), "Distance: 30 mm");
}

#[test]
fn the_ends_on_a_curve_and_on_a_surface_have_their_names() {
    let mut model = Model::with("networkSurface", &flat_surface());
    model.add(
        "keypointCurve",
        &json!({ "shape": "line", "points": [[0, 12, 0], [10, 12, 0]] }),
    );
    model.measure(DISTANCE, &[[4.0, 12.0], [4.0, 5.0]], &[]);
    model.reopen();
    assert_eq!(model.text(), "70 mm");
    assert_eq!(
        model.shown().details,
        [
            "Distance: 70 mm",
            "Point-on-Curve Locator at 40 mm, 120 mm, 0 mm",
            "Point-on-Surface Locator at 40 mm, 50 mm, 0 mm"
        ]
    );
}

#[test]
fn a_radius_stays_at_its_part_of_the_curve() {
    let mut model = Model::with("keypointCurve", &arc(1.0));
    model.measure("Inspect.MeasureRadius", &[[0.0, 1.0]], &[]);
    model.reopen();
    assert_eq!(model.text(), "10 mm");
    model.edit(&arc(2.0));
    assert_eq!(model.text(), "20 mm");
    let [x, y, _] = model.shown().labels[0].3;
    assert!(x.abs() < 1e-6 && (y - 2.0).abs() < 1e-6, "[{x}, {y}]");
}

#[test]
fn a_straight_line_has_an_infinite_radius_and_no_diameter() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let refused = model
        .clicks("Inspect.MeasureDiameter", &[[2.0, 0.0]])
        .unwrap_err();
    assert!(refused.contains("not a circle"), "{refused}");
    model.measure("Inspect.MeasureRadius", &[[2.0, 0.0]], &[]);
    assert_eq!(model.text(), "infinity");
}

#[test]
fn a_diameter_is_two_times_the_radius() {
    let mut model = Model::with("keypointCurve", &arc(1.0));
    model.measure("Inspect.MeasureDiameter", &[[0.0, 1.0]], &[]);
    assert_eq!(model.text(), "20 mm");
}

#[test]
fn an_angle_is_correct_at_90_and_at_180_degrees() {
    let mut model = Model::with("keypointCurve", &line([4.0, 0.0, 0.0]));
    model.add(
        "keypointCurve",
        &json!({ "shape": "line", "points": [[0, 4, 0], [-4, 0, 0]] }),
    );
    let angle = "Inspect.MeasureAngle";
    model.measure(angle, &[[4.0, 0.0], [0.0, 0.0], [0.0, 4.0]], &[]);
    assert_eq!(model.text(), "90 deg");
    let id = model.doc.locator_names()[0].0;
    model.doc.delete_locator(id).unwrap();
    model.measure(angle, &[[4.0, 0.0], [0.0, 0.0], [-4.0, 0.0]], &[]);
    assert_eq!(model.text(), "180 deg");
}

#[test]
fn the_closest_point_is_on_the_surface_and_not_at_the_click() {
    let mut model = Model::with("networkSurface", &flat_surface());
    model.add(
        "keypointCurve",
        &json!({ "shape": "line", "points": [[5, 5, 0.5], [5, 5, 3]] }),
    );
    let anchors = model.clicks("Inspect.ClosestPoint", &[[5.0, 5.0], [2.0, 5.0]]);
    let mut anchors = anchors.unwrap();
    // The two ends of the line are at one pixel, thus the test names the lower one.
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let from_below = ([[5.0, 5.0, 0.2], [0.0, 0.0, 1.0]], [([0.0, 1.0], false)]);
    let lower = evaluated.pick_vertex(&model.doc, from_below.0, &from_below.1, [0.05, 0.0]);
    anchors[0] = format!("vertex:{}", lower.unwrap().unwrap().0);
    let added = model
        .doc
        .add_locator("Inspect.ClosestPoint", &anchors, &[], DOWN);
    added.unwrap();
    assert_eq!(model.text(), "5 mm");
    let foot = model.shown().marks[1];
    let far = crate::vec3::dist(foot, [5.0, 5.0, 0.0]);
    assert!(far < 1e-6, "{foot:?}");
}

#[test]
fn a_tie_has_a_star() {
    let mut model = Model::with("keypointCurve", &arc(2.0));
    let target = model
        .clicks("Inspect.MeasureRadius", &[[0.0, 2.0]])
        .unwrap();
    let (edge, _) = target[0].split_once('@').unwrap();
    let anchors = ["origin/point/center".to_owned(), edge.to_owned()];
    let added = model
        .doc
        .add_locator("Inspect.ClosestPoint", &anchors, &[], DOWN);
    added.unwrap();
    assert_eq!(model.text(), "20 mm *");
}

#[test]
fn a_locator_without_its_geometry_tells_why_and_shows_no_old_value() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    model.measure(DISTANCE, &[[0.0, 0.0], [5.0, 0.0]], &[]);
    let id = model.doc.features().features().last().unwrap().id();
    model.call("features.delete", &json!({ "id": id.0 }));
    let shown = model.shown();
    assert!(shown.labels.is_empty());
    let problem = shown.problem.unwrap();
    assert_eq!(problem, "the point is not in the model now");
}

#[test]
fn a_name_and_a_moved_label_stay_in_the_file() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let id = model.measure(DISTANCE, &[[0.0, 0.0], [5.0, 0.0]], &[]);
    model.doc.rename_locator(id, "wheelbase").unwrap();
    model
        .doc
        .move_locator_label(id, "Distance", [0.0, 1.0, 0.0])
        .unwrap();
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.name, "wheelbase");
    let (_, text, at, measured) = &shown.labels[0];
    assert_eq!((text.as_str(), *at), ("50 mm", [2.5, 1.0, 0.0]));
    assert_eq!(*measured, [2.5, 0.0, 0.0]);
}

#[test]
fn a_file_without_a_locator_stays_byte_for_byte() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let before = PartCodec::save_opd(&model.doc).unwrap();
    assert!(!String::from_utf8_lossy(&before).contains("locators"));
    model.reopen();
    assert_eq!(PartCodec::save_opd(&model.doc).unwrap(), before);
    let id = model.measure(DISTANCE, &[[0.0, 0.0], [5.0, 0.0]], &[]);
    model.doc.delete_locator(id).unwrap();
    assert_eq!(PartCodec::save_opd(&model.doc).unwrap(), before);
}

#[test]
fn reset_gives_the_usual_options_until_the_next_choice() {
    let projected = ("mode".to_owned(), PanelValue::Choice("Projected".into()));
    let prefix = ("prefix".to_owned(), PanelValue::Toggle(true));
    let reset = ("reset".to_owned(), PanelValue::Toggle(true));
    let mut fields = vec![projected, reset];
    let options = LocatorOptions::chosen(&fields, DOWN, &Default::default()).unwrap();
    assert_eq!(options, LocatorOptions::default());
    fields.push(prefix);
    let options = LocatorOptions::chosen(&fields, DOWN, &Default::default()).unwrap();
    assert!(options.show_prefix && options.projected_along.is_none());
}

#[test]
fn a_hidden_locator_stays_in_the_file() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let id = model.measure(DISTANCE, &[[0.0, 0.0], [5.0, 0.0]], &[]);
    model.doc.show_locator(id, false).unwrap();
    model.reopen();
    assert!(model.shown().hidden);
    model.doc.show_locator(id, true).unwrap();
    assert!(!model.shown().hidden);
}

#[test]
fn an_anchor_reads_back_from_its_text() {
    for text in [
        "vertex:0a",
        "edge:0a@0.25",
        "face:0a@0,1",
        "edge:0a",
        "face:0a",
        "point/6",
    ] {
        assert_eq!(text.parse::<LocatorAnchor>().unwrap().to_string(), text);
    }
    for text in ["", "vertex:", "edge:0a@2", "face:0a@0.5", "sketch"] {
        assert!(text.parse::<LocatorAnchor>().is_err(), "{text}");
    }
}

#[test]
fn an_annotation_follows_the_surface_and_a_file_keeps_its_words() {
    let mut model = Model::with("networkSurface", &flat_surface());
    let words = [("text".to_owned(), PanelValue::Text("datum A".into()))];
    model.measure("Inspect.Annotate", &[[2.0, 5.0]], &words);
    model.reopen();
    assert_eq!(model.text(), "datum A");
    let moved = json!({ "bodyIndex": 0, "translation": [3.0, 0.0, 0.0] });
    model.add("moveBody", &moved);
    let shown = model.shown();
    let [x, y, _] = shown.labels[0].3;
    assert!(
        (x - 5.0).abs() < 1e-6 && (y - 5.0).abs() < 1e-6,
        "[{x}, {y}]"
    );
    assert!(shown.is_note);
}

#[test]
fn a_preview_measures_and_does_not_change_the_document() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let anchors = model.clicks(DISTANCE, &[[0.0, 0.0], [5.0, 0.0]]).unwrap();
    let before = PartCodec::save_opd(&model.doc).unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let shown = evaluated.preview_locator(&model.doc, DISTANCE, &anchors, &[], DOWN);
    assert_eq!(shown.unwrap().labels[0].1, "50 mm");
    assert_eq!(PartCodec::save_opd(&model.doc).unwrap(), before);
    assert!(model.doc.locator_names().is_empty());
}

/// A part from a version that had no locators. The file has no section for them, and to open, to
/// measure, and to delete the locator again leaves the content of the next save as it was.
#[test]
fn a_part_of_an_earlier_version_does_not_change() {
    let old =
        include_bytes!("../../../../test-utilities/fixtures/extrusion/extrusion-rect-8mm.opd");
    let mut doc = PartCodec::load_opd(old).unwrap();
    assert!(doc.locator_names().is_empty());
    let before = PartCodec::save_opd(&doc).unwrap();
    assert!(!String::from_utf8_lossy(&before).contains("locators"));
    let at = ["origin/point/center".to_owned()];
    let id = doc.add_locator("Inspect.Annotate", &at, &[], DOWN).unwrap();
    assert_ne!(PartCodec::save_opd(&doc).unwrap(), before);
    doc.delete_locator(id).unwrap();
    assert_eq!(PartCodec::save_opd(&doc).unwrap(), before);
}
