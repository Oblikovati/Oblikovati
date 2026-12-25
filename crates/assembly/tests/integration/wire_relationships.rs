// SPDX-License-Identifier: GPL-2.0-only
//! Wire requests that record constraints and joints. The placements are in `positioning.rs` and
//! `joints.rs`.
use crate::wire_fixture::WireAssembly;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const NEAR: f64 = 1e-6; // tol:test

fn pair() -> WireAssembly {
    WireAssembly::with_bolts(&[[0.0; 3], [5.0, 0.0, 0.0]])
}

/// A request between the two components with more fields.
fn between(more: Value) -> Value {
    let mut request = json!({
        "a": {"occurrence": 1, "entity": "XY Plane"},
        "b": {"occurrence": 2, "entity": "XY Plane"},
        "referenceVector": {"occurrence": 0, "entity": ""},
    });
    let fields = more.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(fields);
    request
}

fn constrain(assembly: &mut WireAssembly, method: &str, more: Value) -> AssemblyConstraintInfo {
    let added: ConstraintResult = assembly.call(method, between(more));
    added.constraint
}

fn join(assembly: &mut WireAssembly, method: &str) -> JointInfo {
    let added: AssemblyJointResult = assembly.call(method, between(json!({"gap": 0.5})));
    added.joint
}

#[test]
fn each_constraint_keeps_its_value_and_its_solution() {
    let cases = [
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
            json!({"offset": 2, "solution": "Aligned"}),
            "Mate:1",
            2.0,
            "aligned",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
            json!({"offset": 0}),
            "Mate:1",
            0.0,
            "opposed",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
            json!({"offset": 3}),
            "Flush:1",
            3.0,
            "",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
            json!({"angle": 0.5, "solution": "directed"}),
            "Angle:1",
            0.5,
            "directed",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
            json!({"plane": {"occurrence": 0, "entity": "YZ Plane"}}),
            "Symmetry:1",
            0.0,
            "",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
            json!({"ratio": 2}),
            "RotateRotate:1",
            2.0,
            "",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
            json!({"distance": 4}),
            "RotateTranslate:1",
            4.0,
            "",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
            json!({"ratio": -1}),
            "TranslateTranslate:1",
            -1.0,
            "",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
            json!({}),
            "Transitional:1",
            0.0,
            "",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
            json!({"kind": "gear", "params": [6, 7]}),
            "Custom:1",
            6.0,
            "",
        ),
    ];
    for (method, more, name, value, solution) in cases {
        let mut assembly = pair();
        let added = constrain(&mut assembly, method, more);
        assert_eq!((added.name.as_str(), added.value), (name, value));
        assert_eq!(added.solution, solution, "{name}");
        let listed: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
        assert_eq!(listed.constraints.unwrap(), [added]);
    }
}

#[test]
fn a_constraint_without_effect_or_on_an_unknown_component_is_refused() {
    let mut assembly = pair();
    let zero = json!({"ratio": 0, "distance": 0, "kind": " "});
    for (method, expected) in [
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
            "non-zero finite ratio",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
            "non-zero finite ratio",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
            "non-zero finite distance",
        ),
        (
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
            "constraint kind, got \" \"",
        ),
    ] {
        let refused = assembly.refusal(method, between(zero.clone()));
        assert!(refused.contains(expected), "{refused}");
    }
    let stranger = json!({"b": {"occurrence": 9, "entity": "XY Plane"}});
    for method in [
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
    ] {
        let refused = assembly.refusal(method, between(stranger.clone()));
        assert!(refused.contains('9'), "{refused}");
    }
    let listed: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    assert!(listed.constraints.unwrap().is_empty());
}

#[test]
fn constraint_limits_need_an_order_and_a_constraint() {
    let mut assembly = pair();
    let id = constrain(
        &mut assembly,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        json!({}),
    )
    .id;
    let limits = |id, max| json!({"id": id, "limits": {"hasMin": true, "min": 1, "hasMax": true, "max": max}});
    let method = METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS;
    let changed: ConstraintResult = assembly.call(method, limits(id, 3));
    let stored = changed.constraint.limits.unwrap();
    assert_eq!((stored.min, stored.max), (1.0, 3.0));
    let refused = assembly.refusal(method, limits(id, 0));
    assert!(refused.contains("min <= max, got 1 > 0"), "{refused}");
    let refused = assembly.refusal(method, limits(8, 3));
    assert!(
        refused.contains("existing constraint id, got 8"),
        "{refused}"
    );
}

#[test]
fn a_new_value_keeps_the_constraint_and_moves_the_component() {
    let mut assembly = pair();
    let flush = METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH;
    let old = constrain(&mut assembly, flush, json!({"offset": 1}));
    let method = METHOD_ASSEMBLY_CONSTRAINTS_SET_VALUE;
    let height = |assembly: &mut WireAssembly| {
        let [first, second] = [1, 2].map(|id| assembly.component(id).transform.cells[11]);
        (second - first).abs()
    };
    assert!((height(&mut assembly) - 1.0).abs() < NEAR);
    for value in [4.0, 0.0] {
        let request = json!({"id": old.id, "value": value});
        let changed: ConstraintResult = assembly.call(method, request);
        let expected = AssemblyConstraintInfo {
            value,
            ..old.clone()
        };
        assert_eq!(changed.constraint, expected);
        assert!((height(&mut assembly) - value).abs() < NEAR);
    }
}

#[test]
fn a_new_value_needs_a_constraint_that_has_one() {
    let mut assembly = pair();
    let method = METHOD_ASSEMBLY_CONSTRAINTS_SET_VALUE;
    let ratio = json!({"ratio": 2});
    let gear = METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE;
    let gear = constrain(&mut assembly, gear, ratio).id;
    let symmetry = json!({"plane": {"occurrence": 1, "entity": "YZ Plane"}});
    let other = METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY;
    let other = constrain(&mut assembly, other, symmetry).id;
    for (id, value, expected) in [
        (gear, 0, "non-zero finite value, got 0"),
        (other, 1, "got kind \"symmetry\""),
        (8, 1, "existing constraint id, got 8"),
    ] {
        let refused = assembly.refusal(method, json!({"id": id, "value": value}));
        assert!(refused.contains(expected), "{refused}");
    }
}

#[test]
fn a_deleted_relationship_leaves_the_others() {
    let mut assembly = pair();
    for _ in 0..2 {
        constrain(
            &mut assembly,
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
            json!({}),
        );
        join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_BALL);
    }
    let first = json!({"id": 1});
    let left: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_DELETE, &first);
    let names: Vec<_> = left
        .constraints
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["Mate:2"]);
    let left: AssemblyJointsResult = assembly.call(METHOD_ASSEMBLY_JOINTS_DELETE, &first);
    let names: Vec<_> = left.joints.unwrap().into_iter().map(|j| j.name).collect();
    assert_eq!(names, ["Ball:2"]);
    for method in [
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
        METHOD_ASSEMBLY_JOINTS_DELETE,
    ] {
        let refused = assembly.refusal(method, &first);
        assert!(refused.contains("got 1"), "{refused}");
    }
}

#[test]
fn a_joint_has_the_freedom_of_its_type_until_it_is_locked() {
    for (method, freedom) in [
        (METHOD_ASSEMBLY_JOINTS_ADD_RIGID, 0),
        (METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL, 1),
        (METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, 1),
        (METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL, 2),
        (METHOD_ASSEMBLY_JOINTS_ADD_PLANAR, 3),
        (METHOD_ASSEMBLY_JOINTS_ADD_BALL, 3),
    ] {
        let joint = join(&mut pair(), method);
        assert_eq!(
            (joint.degrees_of_freedom, joint.gap),
            (freedom, 0.5),
            "{method}"
        );
    }
    let mut assembly = pair();
    join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL);
    let mut state = |request: Value| {
        let changed: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_SET_STATE, request);
        changed.joint
    };
    let locked = state(json!({"id": 1, "locked": true, "protected": true, "gap": 1}));
    assert_eq!((locked.degrees_of_freedom, locked.gap), (0, 1.0));
    let free = state(json!({"id": 1, "locked": false, "linearPosition": 2, "angularPosition": 3}));
    assert_eq!(free.degrees_of_freedom, 2);
    assert!(free.protected, "the request did not name this flag");
    assert_eq!((free.linear_position, free.angular_position), (2.0, 3.0));
}

#[test]
fn a_joint_origin_keeps_offsets_only_in_the_offset_mode() {
    let mut assembly = pair();
    join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL);
    let origin = |which, mode: &str, face| {
        let face = json!({"occurrence": face, "entity": "XY Plane"});
        json!({
            "id": 1, "which": which, "mode": mode, "xOffset": 1, "yOffset": 2,
            "faceA": face, "faceB": face,
        })
    };
    let method = METHOD_ASSEMBLY_JOINTS_SET_ORIGIN;
    let _: AssemblyJointResult = assembly.call(method, origin(1, "offset", 0));
    let last: AssemblyJointResult = assembly.call(method, origin(2, "betweenTwoFaces", 2));
    let joint = last.joint;
    assert_eq!(
        (joint.origin_one_x_offset, joint.origin_one_y_offset),
        (1.0, 2.0)
    );
    assert_eq!(
        (joint.origin_two_x_offset, joint.origin_two_y_offset),
        (0.0, 0.0)
    );
    let modes = [joint.origin_one_mode, joint.origin_two_mode];
    assert_eq!(modes, ["offset", "betweenTwoFaces"]);
    for (request, expected) in [
        (origin(3, "offset", 0), "which in {1, 2}, got 3"),
        (origin(1, "middle", 0), "\"middle\""),
        (origin(1, "betweenTwoFaces", 9), "9"),
    ] {
        let refused = assembly.refusal(method, request);
        assert!(refused.contains(expected), "{refused}");
    }
}

#[test]
fn joint_limits_have_no_order_but_need_a_joint() {
    let mut assembly = pair();
    join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL);
    let limits = |id, max| {
        let limits = json!({"hasAngularMin": true, "angularMin": 1, "hasAngularMax": true, "angularMax": max});
        json!({"id": id, "limits": limits})
    };
    let method = METHOD_ASSEMBLY_JOINTS_SET_LIMITS;
    let changed: AssemblyJointResult = assembly.call(method, limits(1, 2));
    assert_eq!(changed.joint.limits.unwrap().angular_max, 2.0);
    // The window permits a start after the end, thus the API does too (#4378).
    let changed: AssemblyJointResult = assembly.call(method, limits(1, 0));
    let stored = changed.joint.limits.unwrap();
    assert_eq!((stored.angular_min, stored.angular_max), (1.0, 0.0));
    let refused = assembly.refusal(method, limits(6, 2));
    assert!(refused.contains("existing joint id, got 6"), "{refused}");
    let flip = json!({"id": 1, "flip": true});
    let changed: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_SET_FLIP, flip);
    assert!(changed.joint.flip && changed.joint.limits.is_some());
    let refused = assembly.refusal(
        METHOD_ASSEMBLY_JOINTS_SET_FLIP,
        json!({"id": 6, "flip": true}),
    );
    assert!(refused.contains("existing joint id, got 6"), "{refused}");
}

fn drive(joint: u64, settings: Value) -> Value {
    json!({"joint": joint, "settings": settings})
}

#[test]
fn a_drive_preview_samples_its_range_and_moves_one_component() {
    let mut assembly = pair();
    join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_SLIDER);
    let settings = json!({
        "start": 0, "end": 1, "step": 0.4, "repetitionCount": 2, "repetitionStartEndStart": true,
    });
    let before = assembly.components();
    let result: DriveResult = assembly.call(METHOD_ASSEMBLY_DRIVE_PREVIEW, drive(1, settings));
    let frames = result.frames.unwrap();
    let values: Vec<_> = frames.iter().map(|frame| frame.value).collect();
    assert_eq!(values, [0.0, 0.4, 0.8, 1.0, 1.0, 0.8, 0.4, 0.0]);
    for frame in &frames {
        let placements = frame.placements.as_ref().unwrap();
        assert_eq!(placements[0].transform, before[0].transform);
        let along = placements[1].transform.cells[11];
        assert!((along - 0.5 - frame.value).abs() < 1e-7, "{along}");
    }
    assert_eq!(assembly.components(), before, "a preview changes nothing");
}

#[test]
fn a_drive_refuses_a_fixed_joint_a_wrong_variable_and_a_bad_step() {
    let mut assembly = pair();
    join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_RIGID);
    join(&mut assembly, METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL);
    let range = |step: f64, variable: &str, collision: bool| {
        json!({
            "start": 0, "end": 1, "step": step, "variable": variable,
            "collisionDetection": collision,
        })
    };
    for (request, expected) in [
        (drive(1, range(1.0, "", false)), "joint 1 (rigid)"),
        (drive(2, range(1.0, "linear", false)), "variable \"linear\""),
        (drive(2, range(0.0, "", false)), "step=0"),
        (
            drive(2, range(1.0, "", true)),
            "component with evaluated bodies",
        ),
        (drive(5, range(1.0, "", false)), "existing joint id, got 5"),
    ] {
        let refused = assembly.refusal(METHOD_ASSEMBLY_DRIVE_PREVIEW, request);
        assert!(refused.contains(expected), "{refused}");
    }
}
