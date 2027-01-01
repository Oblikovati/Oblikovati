// SPDX-License-Identifier: GPL-2.0-only
//! A pick copies the sketches only when the kind of the item needs them (#4432).
use super::{item_pick::Sight, surface_pick_tests::part_with};
use crate::features::PartFeatureSlice;
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::SelectorKind;
use serde_json::json;

fn copies_sketches(kind: SelectorKind) -> bool {
    let (part, evaluated) = part_with(&json!({
        "kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]
    }));
    let all = [([0.0, 100.0], false)];
    let line = [[0.3, 0.2, 10.0], [0.0, 0.0, -1.0]];
    let sight = Sight::new(&part, line, &all, [0.05, 0.0]);
    evaluated.item_in_sight(&sight, kind).expect("pick");
    sight.has_snapshot()
}

#[test]
fn a_pick_of_body_geometry_does_not_copy_the_sketches() {
    use SelectorKind::{Body, Edge, Face, WorkPlane};
    for kind in [Face, Body, Edge, WorkPlane] {
        assert!(!copies_sketches(kind), "{kind:?}");
    }
}

#[test]
fn a_pick_of_sketch_geometry_reads_the_sketches() {
    use SelectorKind::{AnyEntity, Boundary, Place, Profile, SketchEntity, Vertex};
    for kind in [AnyEntity, Boundary, Place, Profile, SketchEntity, Vertex] {
        assert!(copies_sketches(kind), "{kind:?}");
    }
}

/// Duplicate Object and the scale tools change a curve too, and a curve has no face.
#[test]
fn a_click_on_a_curve_finds_its_body() {
    let (mut part, _) = part_with(&json!({
        "kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]
    }));
    let mut eval = crate::eval::PartEvaluationService::new();
    for points in [
        [[3.0, 0.0, 0.0], [6.0, 0.0, 0.0]],
        [[0.2, 0.5, 2.0], [1.8, 0.5, 2.0]],
        [[0.2, 1.5, 4.0], [1.8, 1.5, 4.0]],
    ] {
        let args = json!({ "points": points, "degree": 1 });
        let request = json!({ "kind": "cvCurve", "args": args }).to_string();
        PartFeatureSlice::dispatch_wire(&mut part, &mut eval, METHOD_FEATURES_ADD, &request)
            .unwrap();
    }
    let evaluated = eval.evaluate(&mut part).unwrap();
    let all = [([0.0, 100.0], false)];
    let body_at = |x: f64, y: f64| {
        let line = [[x, y, 10.0], [0.0, 0.0, -1.0]];
        let sight = Sight::new(&part, line, &all, [0.05, 0.0]);
        evaluated.item_in_sight(&sight, SelectorKind::Body).unwrap()
    };
    assert_eq!(body_at(4.0, 0.02).as_deref(), Some("body/1"));
    assert_eq!(body_at(1.0, 1.0).as_deref(), Some("body/0"));
    assert_eq!(body_at(4.0, 1.0), None, "beside the curve");
    assert_eq!(body_at(1.0, 0.5).as_deref(), Some("body/0"), "on the face");
    assert_eq!(body_at(1.0, 1.5).as_deref(), Some("body/3"), "in front");
}
