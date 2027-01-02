// SPDX-License-Identifier: GPL-2.0-only
//! A click where edges cross in the picture (#4405, `project-curve-on-surface-26`).
use super::super::{item_pick::Sight, surface_pick_tests::part_with};
use crate::{eval::PartEvaluationService, features::PartFeatureSlice};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::SelectorKind;
use serde_json::json;

/// A curve crosses over the top edge X = 2 of a block. One pixel is 0.01 cm.
fn edge_at(x: f64, y: f64) -> String {
    let (mut part, _) = part_with(&json!({
        "kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]
    }));
    let mut eval = PartEvaluationService::new();
    let args = json!({ "points": [[1.0, 1.0, 5.0], [3.0, 1.0, 5.0]], "degree": 1 });
    let request = json!({ "kind": "cvCurve", "args": args }).to_string();
    PartFeatureSlice::dispatch_wire(&mut part, &mut eval, METHOD_FEATURES_ADD, &request).unwrap();
    let evaluated = eval.evaluate(&mut part).unwrap();
    let all = [([0.0, 100.0], false)];
    let sight = Sight::new(&part, [[x, y, 10.0], [0.0, 0.0, -1.0]], &all, [0.08, 0.0]);
    let (_, at) = evaluated.edge_hit(&sight).unwrap().expect("an edge");
    let item = evaluated.item_in_sight(&sight, SelectorKind::Curve);
    assert!(item.unwrap().is_some());
    format!("z{}", at[2])
}

#[test]
fn the_edge_in_front_is_first_where_two_edges_cross() {
    assert_eq!(
        edge_at(2.001, 1.006),
        "z5",
        "the block edge is nearer to the line"
    );
    assert_eq!(edge_at(2.001, 1.05), "z2", "beside the curve");
    assert_eq!(edge_at(2.03, 1.001), "z5");
}

/// Both edges of the corner have the same depth.
#[test]
fn the_nearest_edge_is_first_at_a_corner() {
    assert_eq!(edge_at(2.001, 1.5), "z2");
}
