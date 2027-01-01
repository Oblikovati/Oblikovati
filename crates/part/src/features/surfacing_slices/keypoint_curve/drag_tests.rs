// SPDX-License-Identifier: GPL-2.0-only
//! A keypoint moves in all curves that have it (#4405).
use crate::{
    features::{
        surfacing_slices::keypoint_curve::keypoint_shape,
        test_args_fixture::{Fixture, fixture},
    },
    vec3::{dist, normalize, sub},
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use serde_json::json;

fn chain(arc: [[f64; 3]; 3]) -> (Fixture, [u64; 2]) {
    let mut part = fixture();
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [10, 0, 0]] });
    let line = part.add("keypointCurve", line)["id"].as_u64().unwrap();
    let arc = json!({ "shape": "arc", "points": arc });
    let arc = part.add("keypointCurve", arc)["id"].as_u64().unwrap();
    (part, [line, arc])
}

/// Move the shared keypoint, and give the poles of the line and of the arc.
fn drag(part: &mut Fixture, curves: [u64; 2], to: [f64; 3]) -> Result<[Vec<[f64; 3]>; 2], String> {
    let keypoints = part.doc.keypoints(&curves.into());
    let (_, owners) = keypoints
        .iter()
        .find(|(_, owners)| owners.len() == 2)
        .unwrap();
    let edits = part.doc.moved_keypoint(owners, to);
    for (id, args) in edits.map_err(|cause| cause.to_string())? {
        let change = json!({ "id": id, "args": args });
        part.request(METHOD_FEATURES_EDIT, &change).unwrap();
    }
    Ok(curves.map(|id| {
        let feature = part
            .doc
            .features()
            .get(crate::feature::FeatureId(id))
            .unwrap();
        let shape = keypoint_shape(feature.definition()).unwrap();
        shape.curve().unwrap().control_points
    }))
}

const QUARTER: [[f64; 3]; 3] = [
    [10.0, 0.0, 0.0],
    [17.071_067_8, 2.928_932_2, 0.0],
    [20.0, 10.0, 0.0],
];

#[test]
fn the_curves_stay_connected_and_an_arc_with_a_corner_keeps_its_middle() {
    let middle = [15.0, 5.0, 0.0];
    let (mut part, curves) = chain([[10.0, 0.0, 0.0], middle, [20.0, 0.0, 0.0]]);
    let to = [12.0, 2.0, 0.0];
    let [line, arc] = drag(&mut part, curves, to).unwrap();
    assert!(dist(line[line.len() - 1], to) < 1e-9 && dist(arc[0], to) < 1e-9);
    assert_eq!(line[0], [0.0; 3]);
}

#[test]
fn a_tangent_arc_follows_the_direction_of_the_line() {
    let (mut part, curves) = chain(QUARTER);
    for to in [[12.0, 0.0, 0.0], [11.0, 3.0, 0.0], [9.0, 1.0, 2.0]] {
        let [line, arc] = drag(&mut part, curves, to).unwrap();
        let arrives = normalize(sub(to, line[0]), 1e-9).unwrap();
        let leaves = normalize(sub(arc[1], arc[0]), 1e-9).unwrap();
        assert!(dist(arrives, leaves) < 1e-8, "{arrives:?} {leaves:?}");
        assert!(dist(arc[arc.len() - 1], QUARTER[2]) < 1e-8, "{arc:?}");
    }
}

#[test]
fn a_line_to_the_end_of_its_tangent_arc_is_refused() {
    let (mut part, curves) = chain(QUARTER);
    let refused = drag(&mut part, curves, [4.0, 2.0, 0.0]).unwrap_err();
    assert!(refused.contains("beside the line"), "{refused}");
}
