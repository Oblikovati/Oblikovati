// SPDX-License-Identifier: GPL-2.0-only
//! The origins of a joint on vertices, and the direction that each origin turns to (#4378).

use crate::{
    parts::{block, face, key},
    wire_fixture::{WireAssembly, assert_near, position},
};
use oblikovati_api::wire::*;
use oblikovati_assembly::{
    AssemblyCommandSlice, RelationshipChange as Change, RelationshipKey as Key, RelationshipRecord,
    RelationshipRequest,
};
use oblikovati_part::{EvaluatedPart, ReferenceShape};
use serde_json::json;

const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// Block 1 is grounded at the origin, and block 2 is free; the part gives the keys.
struct Blocks {
    assembly: WireAssembly,
    part: std::sync::Arc<EvaluatedPart>,
}

impl Blocks {
    fn new() -> Self {
        let part = block([1.0; 3]);
        let mut assembly = WireAssembly::with_part(part.clone(), &[[0.0; 3], [5.0, 3.0, 7.0]]);
        assembly.document.set_occurrence_grounded(1, true).unwrap();
        Self { assembly, part }
    }

    fn on(&self, occurrence: u64, entity: String) -> Option<ConstraintGeomRef> {
        Some(ConstraintGeomRef { occurrence, entity })
    }

    fn corner(&self, at: [f64; 3]) -> String {
        key(&self.part, |shape| {
            matches!(shape, ReferenceShape::Point { at: found }
                if (0..3).all(|i| (found[i] - at[i]).abs() < 1e-9))
        })
    }

    /// The corner (0, 0, 1) of block 1 with the corner (1, 0, 1) of block 2, on the top faces.
    fn request(&self, method: &str) -> RelationshipRequest {
        let top = face(&self.part, UP);
        let side = |occurrence: u64| json!({"occurrence": occurrence, "entity": top});
        RelationshipRequest {
            method: method.into(),
            arguments: json!({"a": side(1), "b": side(2)}).to_string(),
            joint_points: [
                self.on(1, self.corner(UP)),
                self.on(2, self.corner([1.0, 0.0, 1.0])),
            ],
            ..RelationshipRequest::default()
        }
    }

    fn change(&mut self, change: &Change) -> Result<Key, String> {
        let (document, sources) = (&mut self.assembly.document, &self.assembly.sources);
        let done = AssemblyCommandSlice::change_relationship(document, sources, change);
        done.map_err(|cause| cause.to_string())
    }

    fn place(&mut self) -> [f64; 3] {
        position(&self.assembly.component(2))
    }

    fn record(&self) -> RelationshipRecord {
        self.assembly.document.relationship_records().remove(0)
    }
}

fn near(actual: [f64; 3], expected: [f64; 3]) {
    let is_near = (0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1e-6);
    assert!(is_near, "{actual:?}, expected {expected:?}");
}

#[test]
fn a_rigid_joint_puts_one_corner_on_the_other() {
    let mut blocks = Blocks::new();
    let request = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID);
    blocks.change(&Change::Add(request.clone())).unwrap();
    near(blocks.place(), [-1.0, 0.0, 0.0]);
    let RelationshipRecord::Joint { points, .. } = blocks.record() else {
        panic!("expected a joint, got {:?}", blocks.record());
    };
    assert_eq!(points, request.joint_points);
}

#[test]
fn an_inverted_joint_turns_the_component_about_the_corner() {
    let mut blocks = Blocks::new();
    let plain = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID);
    let key = blocks.change(&Change::Add(plain.clone())).unwrap();
    let inverted = RelationshipRequest {
        joint_inverted: true,
        ..plain.clone()
    };
    blocks.change(&Change::Replace(key, inverted)).unwrap();
    near(blocks.place(), [1.0, 0.0, 0.0]);
    blocks.change(&Change::Replace(key, plain)).unwrap();
    near(blocks.place(), [-1.0, 0.0, 0.0]);
}

#[test]
fn an_origin_turns_to_the_selected_face() {
    let mut blocks = Blocks::new();
    let to = |blocks: &Blocks, id, normal| blocks.on(id, face(&blocks.part, normal));
    let request = RelationshipRequest {
        joint_alignment: [
            to(&blocks, 1, [1.0, 0.0, 0.0]),
            to(&blocks, 2, [0.0, 1.0, 0.0]),
        ],
        ..blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID)
    };
    blocks.change(&Change::Add(request)).unwrap();
    near(blocks.place(), [0.0, 1.0, 0.0]);
}

#[test]
fn a_joint_that_permits_the_turn_also_follows_a_new_orientation() {
    for method in [
        METHOD_ASSEMBLY_JOINTS_ADD_BALL,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
    ] {
        let mut blocks = Blocks::new();
        let plain = blocks.request(method);
        let key = blocks.change(&Change::Add(plain.clone())).unwrap();
        let before = blocks.place();
        let inverted = RelationshipRequest {
            joint_inverted: true,
            ..plain
        };
        blocks.change(&Change::Replace(key, inverted)).unwrap();
        let after = blocks.place();
        near([after[0], after[1], 0.0], [1.0, 0.0, 0.0]);
        near([before[0], before[1], 0.0], [-1.0, 0.0, 0.0]);
    }
}

#[test]
fn a_direction_that_gives_no_turn_is_refused() {
    let mut blocks = Blocks::new();
    let along_the_axis = blocks.on(1, face(&blocks.part, UP));
    let on_the_other = blocks.on(2, face(&blocks.part, [1.0, 0.0, 0.0]));
    let a_point = blocks.on(1, blocks.corner(UP));
    for wrong in [along_the_axis, on_the_other, a_point] {
        let request = RelationshipRequest {
            joint_alignment: [wrong, None],
            ..blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID)
        };
        let refusal = blocks.change(&Change::Add(request)).unwrap_err();
        assert!(refusal.contains("not parallel to the axis"), "{refusal}");
    }
}

#[test]
fn an_edit_keeps_the_offset_of_an_origin_on_the_same_geometry() {
    let mut blocks = Blocks::new();
    let request = RelationshipRequest {
        joint_points: [None, None],
        ..blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID)
    };
    let key = blocks.change(&Change::Add(request.clone())).unwrap();
    let offset = json!({"id": 1, "which": 1, "mode": "offset", "xOffset": 0.25, "yOffset": 0.0});
    let _: AssemblyJointResult = blocks
        .assembly
        .call(METHOD_ASSEMBLY_JOINTS_SET_ORIGIN, offset);
    let before = blocks.place();
    blocks.change(&Change::Replace(key, request)).unwrap();
    assert_near(blocks.place(), before);
    let RelationshipRecord::Joint { info, .. } = blocks.record() else {
        panic!("expected a joint, got {:?}", blocks.record());
    };
    assert_eq!(info.origin_one_x_offset, 0.25);
}

#[test]
fn the_frame_of_a_joint_is_at_its_first_origin() {
    let mut blocks = Blocks::new();
    let request = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID);
    blocks.change(&Change::Add(request)).unwrap();
    let frame = |id: u64| {
        let (document, sources) = (&blocks.assembly.document, &blocks.assembly.sources);
        AssemblyCommandSlice::joint_frame(document, sources, id)
    };
    let [at, along, across] = frame(1).expect("the joint has its geometry");
    near(at, UP);
    near(along, UP);
    let slope = (0..3).map(|axis| along[axis] * across[axis]).sum::<f64>();
    assert!(slope.abs() < 1e-9, "{across:?} is not across {along:?}");
    assert!(frame(2).is_none(), "the assembly has only one joint");
}

#[test]
fn a_new_joint_puts_its_origins_together() {
    for method in [
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
    ] {
        let mut blocks = Blocks::new();
        let request = blocks.request(method);
        blocks.change(&Change::Add(request)).unwrap();
        near(blocks.place(), [-1.0, 0.0, 0.0]);
    }
}

#[test]
fn a_new_joint_starts_at_the_limit_that_does_not_permit_zero() {
    let mut blocks = Blocks::new();
    let request = RelationshipRequest {
        joint_limits: Some(JointLimits {
            has_linear_min: true,
            linear_min: 2.0,
            ..JointLimits::default()
        }),
        ..blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER)
    };
    blocks.change(&Change::Add(request)).unwrap();
    let [_, _, height] = blocks.place();
    assert!((height.abs() - 2.0).abs() < 1e-6, "got {height}");
}

#[test]
fn a_new_joint_keeps_the_place_that_another_relationship_holds() {
    let mut blocks = Blocks::new();
    let top = face(&blocks.part, UP);
    let side = |occurrence: u64| json!({"occurrence": occurrence, "entity": top});
    let flush = RelationshipRequest {
        method: METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH.into(),
        arguments: json!({"a": side(1), "b": side(2), "offset": 3.0}).to_string(),
        ..RelationshipRequest::default()
    };
    blocks.change(&Change::Add(flush)).unwrap();
    let [_, _, held] = blocks.place();
    let request = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER);
    blocks.change(&Change::Add(request)).unwrap();
    near(blocks.place(), [-1.0, 0.0, held]);
    assert!((held.abs() - 3.0).abs() < 1e-6, "got {held}");
    let records = blocks.assembly.document.relationship_records();
    assert!(records.iter().all(RelationshipRecord::is_healthy));
}

/// The window shows where a joint with a conflict wants the component (#4378).
#[test]
fn a_joint_alone_moves_the_component_that_another_joint_holds() {
    let mut blocks = Blocks::new();
    let held = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID);
    blocks.change(&Change::Add(held)).unwrap();
    let mut other = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_RIGID);
    other.joint_points[1] = blocks.on(2, blocks.corner([0.0, 0.0, 1.0]));
    other.suppressed = true;
    let change = Change::Add(other);
    let (document, sources) = (&mut blocks.assembly.document, &blocks.assembly.sources);
    assert!(AssemblyCommandSlice::connect_alone(document, sources, &change).unwrap());
    near(blocks.place(), [0.0, 0.0, 0.0]);
}

#[test]
fn a_joint_with_another_type_keeps_the_position_of_the_motion_that_it_lost() {
    let mut blocks = Blocks::new();
    let slider = RelationshipRequest {
        joint_position: Some([1.4, 0.0]),
        ..blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER)
    };
    let key = blocks.change(&Change::Add(slider)).unwrap();
    let rotational = blocks.request(METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL);
    blocks.change(&Change::Replace(key, rotational)).unwrap();
    let joints: AssemblyJointsResult = blocks.assembly.call(METHOD_ASSEMBLY_JOINTS_LIST, json!({}));
    let joint = joints.joints.unwrap().remove(0);
    let position = (joint.linear_position, joint.angular_position);
    assert_eq!((joint.type_.as_str(), position), ("rotational", (1.4, 0.0)));
    assert!(
        joint.health.is_empty() || joint.health == "healthy",
        "{joint:?}"
    );
}
