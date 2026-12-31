// SPDX-License-Identifier: GPL-2.0-only
//! The loaded line types of a sketch: in the document, in its file, and in the view (#4430).

use super::super::{DocumentSketchId, DocumentSketches};
use super::SketchCustomLineType;
use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane};
use oblikovati_api::types::{SketchEntityFormat, SketchLineType};
use oblikovati_command_core::{SketchLineStyle, SketchOverlayPalette, SketchRenderPrimitive};
use oblikovati_parameters::ParameterSheet;

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const LINES: [SketchEntityId; 2] = [SketchEntityId(5), SketchEntityId(6)];

fn line_type(name: &str, pattern: &[f64]) -> SketchCustomLineType {
    SketchCustomLineType {
        name: name.into(),
        file: "types.lin".into(),
        pattern: pattern.to_vec(),
    }
}

/// Two lines of 4 cm. Each has a line type of its own.
fn sketches() -> DocumentSketches {
    let mut geometry = Sketch2D::default();
    for (index, line) in LINES.into_iter().enumerate() {
        let ends = [1, 2].map(|end| SketchEntityId(2 * index as u64 + end));
        let y = index as f64;
        geometry.add_point(ends[0], [0.0, y]).expect("start");
        geometry.add_point(ends[1], [4.0, y]).expect("end");
        geometry.add_line(line, ends).expect("line");
    }
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), geometry);
    added.expect("sketch");
    let types = [("LONG", [3.0, -1.0]), ("SHORT", [1.0, -1.0])];
    for (line, (name, pattern)) in LINES.into_iter().zip(types) {
        let loaded = sketches.set_custom_line_type(SKETCH, line_type(name, &pattern));
        loaded.expect("line type");
        let format = SketchEntityFormat {
            line_type: SketchLineType(name.into()),
            ..Default::default()
        };
        let formatted = sketches.set_entity_format(SKETCH, line, format);
        formatted.expect("format");
    }
    sketches
}

fn names(sketches: &DocumentSketches) -> Vec<String> {
    let drafting = sketches.get(SKETCH).expect("sketch").drafting();
    drafting.line_types().map(|it| it.name.clone()).collect()
}

/// The length of the first dash of each line, in pixels of 0.02 cm.
fn first_dashes(sketches: &DocumentSketches) -> Vec<i64> {
    let resolve = |_: &_| Ok((SketchPlane::xy(), Vec::new(), None));
    let combs = (&Default::default(), Default::default());
    let sampler =
        sketches.overlay_sampler(&ParameterSheet::new(Default::default()), "", combs, resolve);
    let batch = sampler.sample(0.01, &SketchOverlayPalette::default());
    let items = batch.expect("strokes").items.into_iter();
    let dashes = items.filter_map(|item| match item.primitive {
        SketchRenderPrimitive::Paths2D {
            paths, line_style, ..
        } => {
            assert_eq!(line_style, SketchLineStyle::Solid);
            Some(((paths[0][1][0] - paths[0][0][0]) / 0.02).round() as i64)
        }
        _ => None,
    });
    dashes.collect()
}

#[test]
fn a_sketch_keeps_each_line_type_and_its_file_has_them_again() {
    let mut sketches = sketches();
    assert_eq!(names(&sketches), ["SHORT", "LONG"]);
    let replaced = sketches.set_custom_line_type(SKETCH, line_type("LONG", &[5.0, -1.0]));
    replaced.expect("line type");
    assert_eq!(names(&sketches), ["LONG", "SHORT"]);

    let mut recipe = sketches.recipe();
    assert_eq!(recipe.version, 23);
    let restored = DocumentSketches::from_recipe(&recipe).expect("saved sketches");
    let drafting = |of: &DocumentSketches| of.get(SKETCH).expect("sketch").drafting().clone();
    assert_eq!(drafting(&restored), drafting(&sketches));
    recipe.version = 22;
    let refused = DocumentSketches::from_recipe(&recipe).unwrap_err();
    assert!(refused.to_string().contains("expected version 23"));
}

#[test]
fn a_sketch_with_one_line_type_keeps_the_earlier_file_version() {
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), Sketch2D::default());
    added.expect("sketch");
    let loaded = sketches.set_custom_line_type(SKETCH, line_type("LONG", &[3.0, -1.0]));
    loaded.expect("line type");
    assert_eq!(sketches.recipe().version, 22);
}

#[test]
fn each_line_has_the_dashes_of_its_own_type() {
    assert_eq!(first_dashes(&sketches()), [18, 6]);
}
