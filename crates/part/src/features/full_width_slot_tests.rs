// SPDX-License-Identifier: GPL-2.0-only
//! A slot with a width of twice its radius has an inner side of radius zero, and older files have no
//! inner side at all. Both make the same body (#4430).
use super::super::test_args_fixture::*;
use oblikovati_foundation::SketchConstraintId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;
use std::f64::consts::PI;

const HEIGHT: f64 = 2.0;
/// The center of the slot, the two ends of the outer side, and the centers of the two caps.
const POINTS: [[f64; 2]; 5] = [[5., 5.], [7., 5.], [5., 7.], [6., 5.], [5., 6.]];

fn id(value: u64) -> SketchEntityId {
    SketchEntityId(value)
}

/// The outer side and the two caps, which meet at the points `joints`.
fn outline(joints: [u64; 2]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (number, at) in (101..).zip(POINTS) {
        sketch.add_point(id(number), at).unwrap();
    }
    for joint in joints.into_iter().filter(|joint| *joint != 101) {
        sketch.add_point(id(joint), POINTS[0]).unwrap();
    }
    let [last, first] = joints;
    let arcs = [
        (111, 101, [102, 103]),
        (112, 105, [103, last]),
        (113, 104, [first, 102]),
    ];
    for (arc, center, ends) in arcs {
        sketch
            .add_arc(id(arc), id(center), ends.map(id), true)
            .unwrap();
    }
    sketch
}

fn older_slot() -> Sketch2D {
    outline([101, 101])
}

fn slot_with_inner_side() -> Sketch2D {
    let mut sketch = outline([106, 107]);
    let ends = [106, 107].map(id);
    sketch.add_arc(id(114), id(101), ends, false).unwrap();
    for (number, curves) in (1..).zip([[111, 112], [111, 113], [114, 112], [114, 113]]) {
        let relation = SketchConstraintId(number);
        sketch
            .add_circular_tangent(relation, curves.map(id))
            .unwrap();
    }
    assert!(sketch.is_collapsed_slot_side(id(114)));
    sketch
}

/// The volume of the extruded slot, and the names of its faces.
fn extruded(slot: Sketch2D) -> (f64, Vec<Vec<u8>>) {
    let mut part = fixture();
    let added = part.doc.add_sketch("Slot", SketchPlane::xy(), slot);
    let index = part.position(added.unwrap().0);
    part.add(
        "extrude",
        json!({ "sketchIndex": index, "distance": "20 mm" }),
    );
    let volume = part.volume();
    let built = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (built.scope(), built.document_guid());
    let bodies = built.evaluation().ordered_body_slots();
    let names = bodies.flat_map(|(_, solid)| solid.face_reference_keys(scope, guid).unwrap());
    (volume, names.collect())
}

#[test]
fn a_full_width_slot_makes_the_body_that_older_files_have() {
    let (volume, names) = extruded(slot_with_inner_side());
    let (older_volume, older_names) = extruded(older_slot());
    // A quarter of a disc of radius 2, without the half disc of one cap, and with that of the other.
    assert!((volume - (PI + PI) * HEIGHT).abs() < 1e-6, "{volume}");
    assert_eq!(volume.to_bits(), older_volume.to_bits());
    assert_eq!(names.len(), 5);
    assert_eq!(names, older_names);
}
