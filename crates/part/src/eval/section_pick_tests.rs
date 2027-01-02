// SPDX-License-Identifier: GPL-2.0-only
//! Which section of a loft a click gives (#4405).
use super::super::{PartEvaluationService, item_pick::Sight};
use crate::{PartFeatureSlice, document::PartDocument};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

/// Lines between the corners. The corners have the numbers after `first`, and the lines are 100
/// higher, because two sketches cannot have the same number.
fn sketch_of(first: u64, corners: &[[f64; 2]], is_closed: bool) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let count = corners.len() as u64;
    for (id, corner) in (first..).zip(corners) {
        sketch.add_point(SketchEntityId(id), *corner).unwrap();
    }
    let sides = if is_closed { count } else { count - 1 };
    for side in 0..sides {
        let ends = [side, (side + 1) % count].map(|at| SketchEntityId(first + at));
        sketch
            .add_line(SketchEntityId(100 + first + side), ends)
            .unwrap();
    }
    sketch
}

/// A closed square from (0, 0) to (2, 2), a line at X = 4, and a curve body at X = 6.
fn model() -> PartDocument {
    let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Sections");
    let square = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
    let sketches = [
        sketch_of(1, &square, true),
        sketch_of(11, &[[4.0, 0.0], [4.0, 2.0]], false),
    ];
    for (name, sketch) in ["Closed", "Open"].into_iter().zip(sketches) {
        part.add_sketch(name, SketchPlane::xy(), sketch).unwrap();
    }
    let args = json!({ "points": [[6.0, 0.0, 0.0], [6.0, 2.0, 0.0]], "degree": 1 });
    let curve = json!({ "kind": "cvCurve", "args": args }).to_string();
    let mut eval = PartEvaluationService::new();
    PartFeatureSlice::dispatch_wire(&mut part, &mut eval, METHOD_FEATURES_ADD, &curve).unwrap();
    part
}

fn section_at(x: f64, y: f64) -> Option<String> {
    item_at(SelectorKind::Section, [x, y])
}

fn item_at(kind: SelectorKind, [x, y]: [f64; 2]) -> Option<String> {
    let mut part = model();
    let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    let all = [([0.0, 100.0], false)];
    let line = [[x, y, 10.0], [0.0, 0.0, -1.0]];
    let sight = Sight::new(&part, line, &all, [0.05, 0.0]);
    let found = evaluated.item_in_sight(&sight, kind);
    found.unwrap_or_default()
}

#[test]
fn a_curve_of_a_closed_profile_and_its_inner_area_give_the_profile() {
    let inside = section_at(1.0, 1.0).expect("a profile");
    assert!(inside.ends_with("/profile/0"), "{inside}");
    assert_eq!(section_at(2.0, 1.0), Some(inside));
}

#[test]
fn an_open_curve_and_an_edge_are_sections() {
    let line = section_at(4.0, 1.0).expect("a curve");
    assert!(line.ends_with("/entity/111"), "{line}");
    let edge = section_at(6.0, 1.0).expect("an edge");
    assert!(edge.starts_with("edge:"), "{edge}");
    assert_eq!(section_at(8.0, 1.0), None);
}

/// Project takes one curve, not the profile around it, and no area.
#[test]
fn a_curve_field_takes_a_sketch_curve_or_an_edge() {
    let curve = |x| item_at(SelectorKind::Curve, [x, 1.0]);
    assert_eq!(curve(1.0), None);
    let side = curve(2.0).expect("a side of the square");
    assert!(side.ends_with("/entity/102"), "{side}");
    let edge = curve(6.0).expect("an edge");
    assert!(edge.starts_with("edge:"), "{edge}");
}

/// The user can select a curve first and start Loft after it.
#[test]
fn a_selected_curve_of_a_profile_becomes_the_profile() {
    let mut part = model();
    let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    let ids: Vec<_> = part
        .sketches()
        .sketches()
        .iter()
        .map(|it| it.id().0)
        .collect();
    let item = |sketch: u64, curve: u64| {
        let row = format!("sketch:{sketch}/entity/{curve}");
        let item = evaluated.row_item(&part, SelectorKind::Section, &row);
        item.unwrap()
    };
    assert_eq!(item(ids[0], 102), format!("sketch:{}/profile/0", ids[0]));
    assert_eq!(item(ids[1], 111), format!("sketch:{}/entity/111", ids[1]));
}
