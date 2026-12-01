// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for representations (`designReps.*`, `positionalReps.*`, `lodReps.*`),
//! contact sets/solver, DS joints, and `assemblyDrive.preview`.

use super::{assembly_with_two_parts, rpc, rpc_empty};
use oblikovati_api::{
    types::{Point, SectionPlane, Vector},
    wire::*,
};
use oblikovati_automation::FileHost;

#[test]
fn representations_design_positional_and_lod_end_to_end() {
    let (mut files, mut guids, occ_a, occ_b) = assembly_with_two_parts();
    let host = FileHost::new(&mut files, &mut guids, "test");

    // Design view reps
    let dv: DesignViewResult = rpc(
        &host,
        METHOD_DESIGN_REPS_CAPTURE,
        &CaptureRepArgs {
            name: "Exploded".into(),
        },
    );
    let dv_id = dv.representation.representation_info.id;
    assert_eq!(dv.representation.representation_info.kind, "designView");

    let dv: DesignViewResult = rpc(
        &host,
        METHOD_DESIGN_REPS_SET_VISIBILITY,
        &SetVisibilityArgs {
            rep: dv_id,
            occurrence: occ_b,
            visible: false,
        },
    );
    assert_eq!(dv.representation.hidden_count, 1);

    let dv: DesignViewResult = rpc(
        &host,
        METHOD_DESIGN_REPS_SET_APPEARANCE,
        &SetAppearanceArgs {
            rep: dv_id,
            occurrence: occ_a,
            appearance_id: "steel-polished".into(),
        },
    );
    assert_eq!(dv.representation.appearance_count, 1);

    let dv: DesignViewResult = rpc(
        &host,
        METHOD_DESIGN_REPS_ADD_SECTION,
        &AddSectionArgs {
            rep: dv_id,
            plane: SectionPlane {
                origin: Point {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                normal: Vector {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                flipped: false,
            },
        },
    );
    assert_eq!(
        dv.representation.section_planes.unwrap_or_default().len(),
        1
    );

    let activated: DesignViewResult =
        rpc(&host, METHOD_DESIGN_REPS_ACTIVATE, &RepRef { id: dv_id });
    assert!(activated.representation.representation_info.active);
    let listed: DesignViewsResult = rpc_empty(&host, METHOD_DESIGN_REPS_LIST);
    assert_eq!(listed.representations.unwrap_or_default().len(), 1);
    let after_del: DesignViewsResult = rpc(&host, METHOD_DESIGN_REPS_DELETE, &RepRef { id: dv_id });
    assert!(after_del.representations.unwrap_or_default().is_empty());

    // Positional reps
    let pos: PositionalResult = rpc(
        &host,
        METHOD_POSITIONAL_REPS_CAPTURE,
        &CaptureRepArgs {
            name: "Open".into(),
        },
    );
    let pos_id = pos.representation.representation_info.id;
    assert_eq!(pos.representation.representation_info.kind, "positional");

    let pos: PositionalResult = rpc(
        &host,
        METHOD_POSITIONAL_REPS_SET_OVERRIDE,
        &SetPositionalOverrideArgs {
            rep: pos_id,
            relationship: 1,
            is_joint: true,
            value: 1.25,
        },
    );
    assert_eq!(pos.representation.override_count, 1);

    let _flex: PositionalResult = rpc(
        &host,
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
        &SetFlexibleArgs {
            rep: pos_id,
            occurrence: occ_b,
            flexible: true,
        },
    );
    let activated: PositionalResult = rpc(
        &host,
        METHOD_POSITIONAL_REPS_ACTIVATE,
        &RepRef { id: pos_id },
    );
    assert!(activated.representation.representation_info.active);
    let listed: PositionalsResult = rpc_empty(&host, METHOD_POSITIONAL_REPS_LIST);
    assert_eq!(listed.representations.unwrap_or_default().len(), 1);
    let after_del: PositionalsResult =
        rpc(&host, METHOD_POSITIONAL_REPS_DELETE, &RepRef { id: pos_id });
    assert!(after_del.representations.unwrap_or_default().is_empty());

    // LOD reps
    let lod: LODResult = rpc(
        &host,
        METHOD_LOD_REPS_CAPTURE,
        &CaptureRepArgs {
            name: "Light".into(),
        },
    );
    let lod_id = lod.representation.representation_info.id;
    assert_eq!(lod.representation.representation_info.kind, "levelOfDetail");

    let lod: LODResult = rpc(
        &host,
        METHOD_LOD_REPS_SET_SUPPRESSED,
        &SetSuppressedArgs {
            rep: lod_id,
            occurrence: occ_b,
            suppressed: true,
        },
    );
    assert_eq!(lod.representation.suppressed_count, 1);

    let activated: LODResult = rpc(&host, METHOD_LOD_REPS_ACTIVATE, &RepRef { id: lod_id });
    assert!(activated.representation.representation_info.active);
    let listed: LODsResult = rpc_empty(&host, METHOD_LOD_REPS_LIST);
    assert_eq!(listed.representations.unwrap_or_default().len(), 1);
    let after_del: LODsResult = rpc(&host, METHOD_LOD_REPS_DELETE, &RepRef { id: lod_id });
    assert!(after_del.representations.unwrap_or_default().is_empty());
}

#[test]
fn contact_ds_joints_and_assembly_drive_end_to_end() {
    let (mut files, mut guids, occ_a, occ_b) = assembly_with_two_parts();
    let host = FileHost::new(&mut files, &mut guids, "test");

    // Contact sets & solver
    let cs: ContactSetResult = rpc(
        &host,
        METHOD_CONTACT_SETS_CREATE,
        &CreateContactSetArgs {
            name: "Gears".into(),
        },
    );
    let cs_id = cs.contact_set.id;
    let cs: ContactSetResult = rpc(
        &host,
        METHOD_CONTACT_SETS_ADD_MEMBER,
        &ContactMemberArgs {
            set: cs_id,
            occurrence: occ_a,
        },
    );
    assert_eq!(cs.contact_set.members.unwrap_or_default(), vec![occ_a]);
    let cs: ContactSetResult = rpc(
        &host,
        METHOD_CONTACT_SETS_REMOVE_MEMBER,
        &ContactMemberArgs {
            set: cs_id,
            occurrence: occ_a,
        },
    );
    assert!(cs.contact_set.members.unwrap_or_default().is_empty());
    let listed: ContactSetsResult = rpc_empty(&host, METHOD_CONTACT_SETS_LIST);
    assert_eq!(listed.contact_sets.unwrap_or_default().len(), 1);

    let solver: ContactSolverResult = rpc(
        &host,
        METHOD_CONTACT_SOLVER_SET_ENABLED,
        &ContactSolverEnableArgs { enabled: true },
    );
    assert!(solver.solver.enabled);
    assert_eq!(solver.solver.set_count, 1);
    let status: ContactSolverResult = rpc_empty(&host, METHOD_CONTACT_SOLVER_STATUS);
    assert!(status.solver.enabled);

    let after_del: ContactSetsResult = rpc(
        &host,
        METHOD_CONTACT_SETS_DELETE,
        &ContactSetRef { id: cs_id },
    );
    assert!(after_del.contact_sets.unwrap_or_default().is_empty());

    // DS joints
    let ds: DSJointResult = rpc(
        &host,
        METHOD_DS_JOINTS_ADD,
        &AddDSJointArgs {
            a: ConstraintGeomRef {
                occurrence: occ_a,
                entity: "face:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: occ_b,
                entity: "face:2".into(),
            },
            type_: "cylindrical".into(),
        },
    );
    assert_eq!(ds.joint.degrees_of_freedom.as_ref().map_or(0, Vec::len), 2);
    let ds_id = ds.joint.id;
    let driven: DSJointResult = rpc(
        &host,
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
        &SetImposedMotionArgs {
            id: ds_id,
            dof_index: 1,
            imposed_motion: "driven".into(),
            value: 1.5,
        },
    );
    let dofs = driven.joint.degrees_of_freedom.expect("dofs");
    assert_eq!(dofs[1].imposed_motion, "driven");
    assert_eq!(dofs[1].value, 1.5);
    let ds_list: DSJointsResult = rpc_empty(&host, METHOD_DS_JOINTS_LIST);
    assert_eq!(ds_list.joints.unwrap_or_default().len(), 1);
    let after_del: DSJointsResult = rpc(
        &host,
        METHOD_DS_JOINTS_DELETE,
        &DeleteDSJointArgs { id: ds_id },
    );
    assert!(after_del.joints.unwrap_or_default().is_empty());

    // Assembly drive preview on a rotational joint
    let joint: AssemblyJointResult = rpc(
        &host,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        &AddJointArgs {
            a: ConstraintGeomRef {
                occurrence: occ_a,
                entity: "face:1".into(),
            },
            b: ConstraintGeomRef {
                occurrence: occ_b,
                entity: "face:2".into(),
            },
            flip: false,
            gap: 0.0,
        },
    );
    let drive: DriveResult = rpc(
        &host,
        METHOD_ASSEMBLY_DRIVE_PREVIEW,
        &DriveJointArgs {
            joint: joint.joint.id,
            settings: DriveSettingsDTO {
                variable: "angular".into(),
                start: 0.0,
                end: 1.0,
                step: 0.5,
                repetition_count: 2,
                repetition_start_end_start: true,
                collision_detection: false,
            },
        },
    );
    let frames = drive.frames.expect("frames");
    assert_eq!(frames.len(), 6);
    assert!(!drive.stopped_by_collision);
    assert!(
        !frames[0]
            .placements
            .as_ref()
            .expect("placements")
            .is_empty()
    );
}
