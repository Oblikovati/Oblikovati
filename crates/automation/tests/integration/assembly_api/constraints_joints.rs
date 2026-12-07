// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `assemblyConstraints.*` and `assemblyJoints.*`.

use super::{assembly_fixture, identity, rpc, rpc_empty, translated};
use oblikovati_api::wire::*;
use oblikovati_automation::FileHost;

#[test]
fn constraints_and_joints_full_surface() {
    let (mut files, mut guids, _, part_a, part_b) = assembly_fixture();
    let host = FileHost::new(&mut files, &mut guids, "test");
    let a: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_a,
            name: "PartA:1".into(),
            transform: identity(),
        },
    );
    let b: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_b,
            name: "PartB:1".into(),
            transform: translated(10.0, 0.0, 0.0),
        },
    );
    let ra = ConstraintGeomRef {
        occurrence: a.occurrence.id,
        entity: "face:1".into(),
    };
    let rb = ConstraintGeomRef {
        occurrence: b.occurrence.id,
        entity: "face:2".into(),
    };

    let mate: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        &AddMateArgs {
            a: ra.clone(),
            b: rb.clone(),
            offset: 2.5,
            solution: "opposed".into(),
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        &AddFlushArgs {
            a: ra.clone(),
            b: rb.clone(),
            offset: 0.0,
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
        &AddAngleArgs {
            a: ra.clone(),
            b: rb.clone(),
            angle: 1.57,
            solution: "directed".into(),
            reference_vector: ConstraintGeomRef::default(),
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
        &AddTangentArgs {
            a: ra.clone(),
            b: rb.clone(),
            inside: true,
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        &AddInsertArgs {
            a: ra.clone(),
            b: rb.clone(),
            offset: 1.0,
            aligned: true,
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
        &AddSymmetryArgs {
            a: ra.clone(),
            b: rb.clone(),
            plane: ra.clone(),
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
        &AddTransitionalArgs {
            a: ra.clone(),
            b: rb.clone(),
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
        &AddRotateRotateArgs {
            a: ra.clone(),
            b: rb.clone(),
            ratio: 2.0,
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
        &AddRotateTranslateArgs {
            a: ra.clone(),
            b: rb.clone(),
            distance: 5.0,
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
        &AddTranslateTranslateArgs {
            a: ra.clone(),
            b: rb.clone(),
            ratio: 1.5,
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
        &AddCustomArgs {
            a: ra.clone(),
            b: rb.clone(),
            kind: "demo.custom".into(),
            params: Some(vec![1.0]),
        },
    );
    let _: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
        &SnapConstraintArgs {
            a: ra.clone(),
            b: rb.clone(),
            prefer: "flush".into(),
        },
    );

    let listed: ConstraintsResult = rpc_empty(&host, METHOD_ASSEMBLY_CONSTRAINTS_LIST);
    assert_eq!(listed.constraints.as_ref().map(Vec::len), Some(12));
    let lim: ConstraintResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
        &SetConstraintLimitsArgs {
            id: mate.constraint.id,
            limits: ConstraintLimits {
                has_min: true,
                min: 0.0,
                has_max: true,
                max: 10.0,
                has_resting: true,
                resting: 2.5,
            },
        },
    );
    assert!(lim.constraint.limits.is_some());
    let solved: AssemblyHealthResult = rpc_empty(&host, METHOD_ASSEMBLY_CONSTRAINTS_SOLVE);
    assert!(solved.converged);
    let health: AssemblyHealthResult = rpc_empty(&host, METHOD_ASSEMBLY_CONSTRAINTS_HEALTH);
    assert_eq!(health.constraints, 12);
    let after_del: ConstraintsResult = rpc(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
        &DeleteAssemblyConstraintArgs {
            id: mate.constraint.id,
        },
    );
    assert_eq!(after_del.constraints.as_ref().map(Vec::len), Some(11));

    let j_args = AddJointArgs {
        a: ra,
        b: rb,
        flip: false,
        gap: 0.0,
    };
    let j_rigid: AssemblyJointResult = rpc(&host, METHOD_ASSEMBLY_JOINTS_ADD_RIGID, &j_args);
    let j_rot: AssemblyJointResult = rpc(&host, METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL, &j_args);
    let _: AssemblyJointResult = rpc(&host, METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, &j_args);
    let _: AssemblyJointResult = rpc(&host, METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL, &j_args);
    let _: AssemblyJointResult = rpc(&host, METHOD_ASSEMBLY_JOINTS_ADD_PLANAR, &j_args);
    let _: AssemblyJointResult = rpc(&host, METHOD_ASSEMBLY_JOINTS_ADD_BALL, &j_args);
    assert_eq!(j_rigid.joint.degrees_of_freedom, 0);
    assert_eq!(j_rot.joint.degrees_of_freedom, 1);

    let j_list: AssemblyJointsResult = rpc_empty(&host, METHOD_ASSEMBLY_JOINTS_LIST);
    assert_eq!(j_list.joints.as_ref().map(Vec::len), Some(6));
    let flipped: AssemblyJointResult = rpc(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_FLIP,
        &SetJointFlipArgs {
            id: j_rot.joint.id,
            flip: true,
        },
    );
    assert!(flipped.joint.flip);
    let j_lim: AssemblyJointResult = rpc(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
        &SetJointLimitsArgs {
            id: j_rot.joint.id,
            limits: JointLimits {
                has_linear_min: false,
                linear_min: 0.0,
                has_linear_max: false,
                linear_max: 0.0,
                has_angular_min: true,
                angular_min: -1.0,
                has_angular_max: true,
                angular_max: 1.0,
            },
        },
    );
    assert!(j_lim.joint.limits.is_some());
    let j_orig: AssemblyJointResult = rpc(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
        &SetJointOriginArgs {
            id: j_rot.joint.id,
            which: 1,
            mode: "offset".into(),
            x_offset: 1.5,
            y_offset: -2.0,
            face_a: ConstraintGeomRef::default(),
            face_b: ConstraintGeomRef::default(),
        },
    );
    assert_eq!(j_orig.joint.origin_one_mode, "offset");
    let j_state: AssemblyJointResult = rpc(
        &host,
        METHOD_ASSEMBLY_JOINTS_SET_STATE,
        &SetJointStateArgs {
            id: j_rot.joint.id,
            gap: Some(Box::new(1.25)),
            linear_position: Some(Box::new(0.0)),
            angular_position: Some(Box::new(0.5)),
            locked: Some(Box::new(true)),
            protected: Some(Box::new(true)),
        },
    );
    assert!(
        j_state.joint.locked && j_state.joint.protected && j_state.joint.degrees_of_freedom == 0
    );
    let j_del: AssemblyJointsResult = rpc(
        &host,
        METHOD_ASSEMBLY_JOINTS_DELETE,
        &DeleteJointArgs {
            id: j_rigid.joint.id,
        },
    );
    assert_eq!(j_del.joints.as_ref().map(Vec::len), Some(5));
}
