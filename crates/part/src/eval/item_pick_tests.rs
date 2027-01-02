// SPDX-License-Identifier: GPL-2.0-only
//! A pick copies the sketches only when the kind of the item needs them (#4432).
use super::{item_pick::Sight, surface_pick_tests::part_with};
use crate::{features::PartFeatureSlice, sketch::Sketch2D};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::SelectorKind;
use oblikovati_sketch::SketchEntityId;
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
    use SelectorKind::{AnyEntity, Boundary, Curve, Place, Profile, SketchEntity, Vertex};
    for kind in [
        AnyEntity,
        Boundary,
        Curve,
        Place,
        Profile,
        SketchEntity,
        Vertex,
    ] {
        assert!(copies_sketches(kind), "{kind:?}");
    }
}

/// Project, Revolve Surface, and the curve tools take both (#4405).
#[test]
fn a_curve_field_takes_an_edge_first_and_then_a_sketch_curve() {
    let (mut part, _) = part_with(&json!({
        "kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]
    }));
    let mut sketch = Sketch2D::default();
    let [start, end, line] = [1, 2, 3].map(SketchEntityId);
    sketch.add_point(start, [1.0, 2.0]).unwrap();
    sketch.add_point(end, [5.0, 2.0]).unwrap();
    sketch.add_line(line, [start, end]).unwrap();
    let plane = crate::sketch::SketchPlane::xy();
    let id = part.add_sketch("Sketch1", plane, sketch).unwrap();
    let mut eval = crate::eval::PartEvaluationService::new();
    let evaluated = eval.evaluate(&mut part).unwrap();
    let all = [([0.0, 100.0], false)];
    let item_at = |x: f64| {
        let sight = Sight::new(&part, [[x, 2.0, 10.0], [0.0, 0.0, -1.0]], &all, [0.05, 0.0]);
        evaluated
            .item_in_sight(&sight, SelectorKind::Curve)
            .unwrap()
    };
    let curve = format!("sketch:{}/entity/3", id.0);
    assert_eq!(item_at(4.0), Some(curve.clone()));
    assert!(item_at(1.5).is_some_and(|item| item.starts_with("edge:")));
    let row = |item: &str| evaluated.row_item(&part, SelectorKind::Curve, item);
    assert_eq!(row(&curve).unwrap(), curve);
    assert!(row(&format!("sketch:{}", id.0)).is_err(), "not one curve");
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

/// Two parallel lines are one line in the picture, and the click takes the one in front.
#[test]
fn a_click_takes_the_edge_in_front_of_an_edge_at_the_same_place() {
    for [first, second] in [[0.0, 2.0], [2.0, 0.0]] {
        let mut part = crate::features::test_args_fixture::fixture();
        let line = |z: f64| json!({ "points": [[5.0, 0.0, z], [5.0, 4.0, z]], "degree": 1 });
        part.add("cvCurve", line(first));
        part.add("cvCurve", line(second));
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        for [x, aperture] in [[5.0, 0.1], [5.03, 0.1], [4.95, 0.1]] {
            let sight = [[x, 2.0, 10.0], [0.0, 0.0, -1.0]];
            let seen = [([0.0, 100.0], false)];
            let hit = evaluated.pick_edge_item(&part.doc, sight, &seen, [aperture, 0.0]);
            let (_, at) = hit.unwrap().expect("an edge");
            assert!((at[2] - 2.0).abs() < 1e-9, "{at:?} at x = {x}");
        }
    }
}
