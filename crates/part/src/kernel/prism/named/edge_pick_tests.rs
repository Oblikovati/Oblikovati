// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{
    Fixture, fixture,
    topology_name_tests::{mesh_part, sheet},
};
use serde_json::json;

/// The distance of each edge, without the boxes.
fn slow_hits(
    body: &NamedSolid,
    part: &crate::eval::EvaluatedPart,
    line: [[f64; 3]; 2],
) -> Vec<NamedEdgeHit> {
    let end = std::array::from_fn(|i| line[0][i] + 100.0 * line[1][i]);
    let owner = (part.scope(), part.document_guid());
    body.edge_hits_on_segment(owner.0, owner.1, [line[0], end])
        .unwrap()
}

/// Each line through the bodies of `part` gives the same edges as a look at each edge.
fn assert_same_edges(mut part: Fixture, lines: &[[[f64; 3]; 2]], aperture: [f64; 2]) -> usize {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let owner: (&DocumentEditHistory, _) = (evaluated.scope(), evaluated.document_guid());
    let mut most = 0;
    for body in evaluated.evaluation().ordered_bodies() {
        for line in lines {
            let (hits, tests) = body.counted_edge_hits(owner, *line, aperture).unwrap();
            let mut expected = slow_hits(body, &evaluated, *line);
            expected.retain(|hit| hit.distance <= aperture[0] + aperture[1] * hit.reach);
            let keys =
                |hits: &[NamedEdgeHit]| hits.iter().map(|hit| hit.key.clone()).collect::<Vec<_>>();
            assert_eq!(keys(&hits), keys(&expected), "{line:?}");
            most = most.max(tests);
        }
    }
    most
}

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const OBLIQUE: [f64; 3] = [0.6, 0.0, -0.8];

/// The mesh has 3120 edges, and the line looks at some of them only.
#[test]
fn a_mesh_gives_the_edges_near_the_line() {
    let lines = [
        [[16.02, 16.4, 50.0], DOWN],
        [[16.0, 16.0, 50.0], DOWN],
        [[-20.0, 9.3, 50.0], OBLIQUE],
        [[90.0, 90.0, 50.0], DOWN],
    ];
    let part = || mesh_part(&sheet(32, 0.0, |_, _| false));
    assert!(assert_same_edges(part(), &lines, [0.1, 0.0]) < 60);
    assert_same_edges(part(), &lines, [0.05, 0.004]);
}

/// A cone has an apex, a cylinder a seam, and a sphere an edge without a length.
#[test]
fn a_body_with_curved_edges_gives_the_same_edges() {
    let cone = json!({ "kind": "cylinderCone", "bottom": [0, 0, 0], "top": [0, 0, 2],
        "bottomRadius": 1.0, "topRadius": 0.0 });
    let rod = json!({ "kind": "cylinderCone", "bottom": [4, 0, 0], "top": [4, 0, 2],
        "bottomRadius": 1.0, "topRadius": 1.0 });
    let ball = json!({ "kind": "sphere", "center": [8, 0, 0], "radius": 1.0 });
    let mut part = fixture();
    [cone, rod, ball]
        .iter()
        .for_each(|shape| part.add_primitive(shape));
    let places = [
        [1.0, 0.0],
        [0.0, 0.0],
        [5.02, 0.0],
        [4.0, 1.0],
        [9.0, 0.0],
        [8.0, 0.0],
    ];
    let lines = places.map(|[x, y]| [[x, y, 50.0], DOWN]);
    assert_same_edges(part, &lines, [0.1, 0.0]);
}

#[test]
fn a_body_behind_the_eye_gives_no_edge() {
    let mut part = mesh_part(&sheet(2, 0.0, |_, _| false));
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let (scope, document) = (evaluated.scope(), evaluated.document_guid());
    let up = [[1.0, 1.0, 50.0], [0.0, 0.0, 1.0]];
    let hits = |line, radius| body.edge_hits_on_ray(scope, document, line, radius);
    assert_eq!(hits(up, 0.1).unwrap(), Vec::new());
    assert!(hits(up, 0.0).is_err());
    assert!(hits([up[0], [0.0; 3]], 0.1).is_err());
}
