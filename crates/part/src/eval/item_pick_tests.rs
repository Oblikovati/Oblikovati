// SPDX-License-Identifier: GPL-2.0-only
//! A pick copies the sketches only when the kind of the item needs them (#4432).
use super::{item_pick::Sight, surface_pick_tests::part_with};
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
    use SelectorKind::{AnyEntity, Boundary, Profile, SketchEntity, Vertex};
    for kind in [AnyEntity, Boundary, Profile, SketchEntity, Vertex] {
        assert!(copies_sketches(kind), "{kind:?}");
    }
}
