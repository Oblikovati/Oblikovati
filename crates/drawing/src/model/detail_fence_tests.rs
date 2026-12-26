// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use serde_json::json;

fn detail(shape: &str) -> DrawingDetailSpec {
    let spec = json!({"identifier": "B", "fenceShape": shape,
        "fenceCenterMm": [10.0, 0.0], "fenceExtentsMm": [5.0, 5.0]});
    serde_json::from_value(spec).unwrap()
}

#[test]
fn a_point_is_near_the_line_of_a_fence_and_not_near_its_middle() {
    let parent = [100.0, 150.0];
    for shape in ["circular", "rectangular"] {
        let gap = |at| detail(shape).gap_to_fence(parent, at);
        assert_eq!(gap([115.0, 150.0]), 0.0, "{shape}");
        assert_eq!(gap([110.0, 150.0]), 5.0, "{shape}");
        assert_eq!(gap([118.0, 150.0]), 3.0, "{shape}");
    }
    assert_eq!(
        detail("rectangular").gap_to_fence(parent, [118.0, 159.0]),
        5.0
    );
}

#[test]
fn a_line_from_the_middle_leaves_the_fence_at_its_side() {
    for shape in ["circular", "rectangular"] {
        for along in [[1.0, 0.0], [0.0, -1.0]] {
            assert_eq!(detail(shape).fence_reach(along), 5.0, "{shape} {along:?}");
        }
    }
    assert_eq!(detail("rectangular").fence_reach([0.6, 0.8]), 6.25);
}
