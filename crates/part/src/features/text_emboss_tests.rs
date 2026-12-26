// SPDX-License-Identifier: GPL-2.0-only
//! The letters of a sketch text as the profile of an Emboss (#4426).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use crate::{codec::PartCodec, eval::PartEvaluationService, feature::part::PartFeatureDefinition};
use oblikovati_api::wire::{
    AddEntityIDResult, AddTextArgs, METHOD_SKETCH_ADD_TEXT, METHOD_SKETCH_SET_TEXT_FONT,
    SetTextFontArgs, SetTextFontResult,
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions,
    SketchToolSlice, SketchWireSession,
};
use serde_json::{Value, json};

const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../gui/assets/fonts/LiberationSans-Regular.ttf"
);
/// The areas of O, 8, and I in the outline table of the font, for a height of 5 mm.
const LETTERS: f64 = (0.169_711_152_712_504 + 0.153_640_667_597_453 + 0.064_162_969_589_233) * 0.25;

/// One sketch that gets its text from the sketch commands, as the application does it.
struct TextSketch {
    sketches: DocumentSketches,
    ids: RecipeIdAllocator,
    session: SketchWireSession,
}

impl TextSketch {
    fn new(geometry: Sketch2D) -> Self {
        let mut sketches = DocumentSketches::default();
        let id = DocumentSketchId(900);
        sketches
            .add(id, "Text", SketchPlane::xy(), geometry)
            .unwrap();
        Self {
            sketches,
            ids: RecipeIdAllocator::restore(Some(1000), &[]).unwrap(),
            session: SketchWireSession::default(),
        }
    }

    fn call<Args: serde::Serialize, Reply: serde::de::DeserializeOwned>(
        &mut self,
        method: &str,
        args: &Args,
    ) -> Reply {
        let reply = SketchToolSlice::dispatch_extra_wire(
            &mut self.sketches,
            &mut self.ids,
            "4f424c4b-5654-4000-8000-000000000001".parse().unwrap(),
            UnitsOfMeasure::default(),
            &mut self.session,
            method,
            &serde_json::to_vec(args).unwrap(),
        );
        serde_json::from_slice(&reply.unwrap().unwrap()).unwrap()
    }

    fn write(&mut self, text: &str, at: [f64; 2]) -> u64 {
        let args = AddTextArgs {
            sketch_index: 0,
            anchor: Some(at.to_vec()),
            text: text.into(),
            height: "5 mm".into(),
            ..AddTextArgs::default()
        };
        let text: AddEntityIDResult = self.call(METHOD_SKETCH_ADD_TEXT, &args);
        let args = SetTextFontArgs {
            sketch_index: 0,
            entity_id: text.entity_id,
            family: String::new(),
            path: FONT.into(),
        };
        let _: SetTextFontResult = self.call(METHOD_SKETCH_SET_TEXT_FONT, &args);
        text.entity_id
    }
}

struct TextPart {
    part: Fixture,
    sketch: u64,
    text: u64,
}

impl TextPart {
    /// A text on the top of the box from (1, 0, 0) to (2, 1, 2) cm.
    fn new(geometry: Sketch2D, letters: &str) -> Self {
        let mut source = TextSketch::new(geometry);
        let text = source.write(letters, [1.1, 0.3]);
        let geometry = source.sketches.get(DocumentSketchId(900)).unwrap();
        let axes = ([0.0, 0.0, 2.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let options = SketchPlaneOptions::default();
        let top = SketchPlane::new(axes.0, axes.1, axes.2, options).unwrap();
        let mut part = fixture();
        part.add_box();
        let geometry = geometry.geometry().clone();
        let sketch = part.doc.add_sketch("Label", top, geometry).unwrap().0;
        Self { part, sketch, text }
    }

    /// The API index of the sketch; the item texts have its identity.
    fn index(&self) -> i64 {
        let sketches = self.part.doc.sketches();
        sketches.path_index(DocumentSketchId(self.sketch)).unwrap()
    }

    fn args(&self) -> Value {
        json!({ "sketchIndex": self.index(), "textEntity": self.text, "depth": "1 mm" })
    }
}

/// The letters are small, thus the limit is also small.
fn assert_volume(part: &mut Fixture, expected: f64) {
    let volume = part.volume();
    assert!((volume - expected).abs() < 1e-8, "{volume} != {expected}");
}

#[test]
fn letters_are_raised_and_engraved_with_their_holes() {
    for (kind, volume) in [("fromFace", 1.0), ("engraveFromFace", -1.0)] {
        let mut label = TextPart::new(Sketch2D::default(), "O8I");
        let mut args = label.args();
        args["type"] = json!(kind);
        label.part.add("emboss", args);
        assert_volume(&mut label.part, 2.0 + volume * LETTERS * 0.1);
    }
}

#[test]
fn an_engraved_text_comes_back_from_the_panel_and_from_a_file() {
    let mut label = TextPart::new(Sketch2D::default(), "O8I");
    let item = format!("sketch:{}/entity/{}", label.sketch, label.text);
    let values = [("profile", selected([&item])), ("depth", typed("2 mm"))];
    label.part.panel(Kind::Emboss, &values);
    assert_volume(&mut label.part, 2.0 + LETTERS * 0.2);
    let saved = PartCodec::save_opd(&label.part.doc).unwrap();
    let mut opened = Fixture {
        doc: PartCodec::load_opd(&saved).unwrap(),
        eval: PartEvaluationService::new(),
    };
    assert_eq!(opened.last(), label.part.last());
    assert_volume(&mut opened, 2.0 + LETTERS * 0.2);
    let PartFeatureDefinition::SketchEmboss(emboss) = opened.last() else {
        panic!("{:?}", opened.last());
    };
    assert_eq!(emboss.text(), Some(SketchEntityId(label.text)));
}

#[test]
fn a_text_does_not_stop_the_profiles_of_its_sketch() {
    let mut square = Sketch2D::default();
    let corners = [[1.0, 0.0], [1.1, 0.0], [1.1, 0.1], [1.0, 0.1]];
    for (id, corner) in (301..).zip(corners) {
        square.add_point(SketchEntityId(id), corner).unwrap();
    }
    for (id, [start, end]) in (305..).zip([[301, 302], [302, 303], [303, 304], [304, 301]]) {
        let ends = [SketchEntityId(start), SketchEntityId(end)];
        square.add_line(SketchEntityId(id), ends).unwrap();
    }
    let mut label = TextPart::new(square, "I");
    let args = json!({ "sketchIndex": label.index(), "profileIndex": 0, "depth": "1 mm" });
    label.part.add("emboss", args);
    assert_volume(&mut label.part, 2.001);
}

#[test]
fn a_text_without_letters_is_not_a_profile() {
    let mut label = TextPart::new(Sketch2D::default(), " ");
    let refused = label.part.try_add("emboss", label.args()).unwrap_err();
    assert!(refused.contains("expected letters"), "{refused}");
}

#[test]
fn a_click_at_the_letters_or_at_the_browser_row_selects_the_text() {
    let mut label = TextPart::new(Sketch2D::default(), "O8I");
    let item = format!("sketch:{}/entity/{}", label.sketch, label.text);
    let part = &label.part.doc;
    let shape = label.part.eval.evaluate(&mut part.clone()).unwrap();
    let pick = |x: f64, y: f64| {
        let line = [[x, y, 10.0], [0.0, 0.0, -1.0]];
        let all = [([0.0, f64::INFINITY], false)];
        let picked = shape.pick_item(part, SelectorKind::Profile, line, &all, [0.05, 0.0]);
        picked.unwrap()
    };
    // The middle of the hole in the letter O, and a point above the text.
    assert_eq!(pick(1.29, 0.47), Some(item.clone()));
    assert_ne!(pick(1.29, 0.9), Some(item.clone()));
    let row = format!("sketch:{}", label.sketch);
    let from_row = shape.row_item(part, SelectorKind::Profile, &row);
    assert_eq!(from_row.unwrap(), item);
    assert!(shape.item_outline(part, &item).unwrap().len() > 20);
}

#[test]
fn a_pattern_of_a_text_is_refused_by_name() {
    let mut label = TextPart::new(Sketch2D::default(), "I");
    label.part.add("emboss", label.args());
    let args = json!({
        "sourceFeatures": ["Emboss1"], "countX": 2, "stepX": [0.2, 0.0, 0.0]
    });
    let reply = label.part.try_add("patternRectangular", args);
    let answer = format!("{reply:?}");
    assert!(answer.contains("a copy of an embossed text"), "{answer}");
}
