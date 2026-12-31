// SPDX-License-Identifier: GPL-2.0-only
//! What Align Surface does with a trimmed surface (#4405).
use super::in_place_edits_tests::{
    EDITED, assert_areas, edited_areas, faces, failures, part_with_a_trimmed_surface,
};
use crate::surfacing::trim_extend::TrimKeepRegion;
use serde_json::{Value, json};

/// The trim removed the side at the greatest U. The align moved it, thus the visible edge did not
/// come to the other surface and nobody got a message.
#[test]
fn an_align_of_a_side_that_the_trim_removed_is_a_failure() {
    let (mut part, before) = part_with_a_trimmed_surface(TrimKeepRegion::KeepInside);
    let current = faces(&mut part).remove(EDITED).key;
    let args = json!({ "masterFaceKey": before[2].key, "slaveFaceKey": current,
                       "masterEdgeKey": "uMin", "slaveEdgeKey": "uMax", "continuity": "g1" });
    let made = part.try_add("alignSurface", args).unwrap().to_string();
    assert!(made.contains("Untrim or use a natural boundary"), "{made}");
    let areas = edited_areas(&mut part, &before);
    assert_eq!(areas.len(), 1);
    assert!((areas[0] - 21.0).abs() < 1e-6, "{areas:?}");
}

/// The arguments of an alignment that changes the trimmed surface as the fixed one.
fn align_both(trimmed: &str, moved: &str, edges: [&str; 2], intersection: &str) -> Value {
    json!({ "masterFaceKey": trimmed, "slaveFaceKey": moved, "masterEdgeKey": edges[0],
            "slaveEdgeKey": edges[1], "continuity": "g1", "modify": "both",
            "intersection": intersection })
}

#[test]
fn an_align_of_both_surfaces_keeps_the_trims_of_the_fixed_one() {
    // The other surface comes over the gap of 3 cm2, or both come over a half of it.
    for (intersection, areas) in [("fixed", [21.0, 39.0]), ("free", [22.5, 37.5])] {
        let (mut part, before) = part_with_a_trimmed_surface(TrimKeepRegion::KeepInside);
        let trimmed = faces(&mut part).remove(EDITED).key;
        let args = align_both(&trimmed, &before[0].key, ["uMin", "uMax"], intersection);
        part.add("alignSurface", args);
        assert_eq!(failures(&mut part), "", "{intersection}");
        assert_areas(&mut part, &before, &areas, intersection);
    }
}

#[test]
fn an_align_of_both_surfaces_at_a_trimmed_side_of_the_fixed_one_is_a_failure() {
    let (mut part, before) = part_with_a_trimmed_surface(TrimKeepRegion::KeepInside);
    let trimmed = faces(&mut part).remove(EDITED).key;
    let args = align_both(&trimmed, &before[2].key, ["uMax", "uMin"], "fixed");
    let made = part.try_add("alignSurface", args).unwrap().to_string();
    assert!(made.contains("Untrim or use a natural boundary"), "{made}");
}
