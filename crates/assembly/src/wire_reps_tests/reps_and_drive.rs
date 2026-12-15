// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for design/positional/LOD reps, contact sets, DS joints, and drive preview (#4308).

use super::{query, two_occ_assembly, wire};
use crate::AssemblyCommandSlice;
use oblikovati_api::{
    types::{Point, SectionPlane, Vector},
    wire::*,
};
use serde_json::json;

#[test]
fn representations_contact_ds_joints_and_drive_round_trip() {
    let (mut doc, a, b) = two_occ_assembly();

    // Design views.
    let dv: DesignViewResult = wire(
        &mut doc,
        METHOD_DESIGN_REPS_CAPTURE,
        &CaptureRepArgs {
            name: "Exploded".into(),
        },
    );
    let dv_id = dv.representation.representation_info.id;
    let dv: DesignViewResult = wire(
        &mut doc,
        METHOD_DESIGN_REPS_SET_VISIBILITY,
        &SetVisibilityArgs {
            rep: dv_id,
            occurrence: b,
            visible: false,
        },
    );
    assert_eq!(dv.representation.hidden_count, 1);
    let dv: DesignViewResult = wire(
        &mut doc,
        METHOD_DESIGN_REPS_SET_APPEARANCE,
        &SetAppearanceArgs {
            rep: dv_id,
            occurrence: a,
            appearance_id: "steel".into(),
        },
    );
    assert_eq!(dv.representation.appearance_count, 1);
    let dv: DesignViewResult = wire(
        &mut doc,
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
    assert_eq!(dv.representation.section_planes.unwrap().len(), 1);
    assert!(
        wire::<_, DesignViewResult>(&mut doc, METHOD_DESIGN_REPS_ACTIVATE, &RepRef { id: dv_id })
            .representation
            .representation_info
            .active
    );
    assert_eq!(
        query::<_, DesignViewsResult>(&doc, METHOD_DESIGN_REPS_LIST, &json!({}))
            .representations
            .unwrap()
            .len(),
        1
    );
    assert!(
        wire::<_, DesignViewsResult>(&mut doc, METHOD_DESIGN_REPS_DELETE, &RepRef { id: dv_id })
            .representations
            .unwrap()
            .is_empty()
    );

    // Add a rotational joint so positional rep + drive preview exercise joint overrides and frames.
    let joint_raw = AssemblyCommandSlice::dispatch_wire(
        &mut doc,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        &json!({
            "a": {"occurrence": a, "entity": "face:0"},
            "b": {"occurrence": b, "entity": "face:1"},
            "gap": 0.0
        })
        .to_string(),
    )
    .unwrap();
    let joint_id = serde_json::from_str::<serde_json::Value>(&joint_raw).unwrap()["joint"]["id"]
        .as_u64()
        .unwrap();

    // Positional reps.
    let pos: PositionalResult = wire(
        &mut doc,
        METHOD_POSITIONAL_REPS_CAPTURE,
        &CaptureRepArgs {
            name: String::new(),
        },
    );
    let pos_id = pos.representation.representation_info.id;
    let pos: PositionalResult = wire(
        &mut doc,
        METHOD_POSITIONAL_REPS_SET_OVERRIDE,
        &SetPositionalOverrideArgs {
            rep: pos_id,
            relationship: joint_id,
            is_joint: true,
            value: 0.75,
        },
    );
    assert_eq!(pos.representation.override_count, 1);
    let _ = wire::<_, PositionalResult>(
        &mut doc,
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
        &SetFlexibleArgs {
            rep: pos_id,
            occurrence: b,
            flexible: true,
        },
    );
    assert!(
        wire::<_, PositionalResult>(
            &mut doc,
            METHOD_POSITIONAL_REPS_ACTIVATE,
            &RepRef { id: pos_id }
        )
        .representation
        .representation_info
        .active
    );
    assert_eq!(
        query::<_, PositionalsResult>(&doc, METHOD_POSITIONAL_REPS_LIST, &json!({}))
            .representations
            .unwrap()
            .len(),
        1
    );
    assert!(
        wire::<_, PositionalsResult>(
            &mut doc,
            METHOD_POSITIONAL_REPS_DELETE,
            &RepRef { id: pos_id }
        )
        .representations
        .unwrap()
        .is_empty()
    );

    // LOD reps.
    let lod: LODResult = wire(
        &mut doc,
        METHOD_LOD_REPS_CAPTURE,
        &CaptureRepArgs {
            name: "Light".into(),
        },
    );
    let lod_id = lod.representation.representation_info.id;
    assert_eq!(
        wire::<_, LODResult>(
            &mut doc,
            METHOD_LOD_REPS_SET_SUPPRESSED,
            &SetSuppressedArgs {
                rep: lod_id,
                occurrence: b,
                suppressed: true
            }
        )
        .representation
        .suppressed_count,
        1
    );
    assert!(
        wire::<_, LODResult>(&mut doc, METHOD_LOD_REPS_ACTIVATE, &RepRef { id: lod_id })
            .representation
            .representation_info
            .active
    );
    assert_eq!(
        query::<_, LODsResult>(&doc, METHOD_LOD_REPS_LIST, &json!({}))
            .representations
            .unwrap()
            .len(),
        1
    );
    assert!(
        wire::<_, LODsResult>(&mut doc, METHOD_LOD_REPS_DELETE, &RepRef { id: lod_id })
            .representations
            .unwrap()
            .is_empty()
    );
    // Unsuppress b so drive_preview sees it moving.
    doc.set_occurrence_suppressed(b, false).unwrap();

    // Contact sets & solver.
    let cs: ContactSetResult = wire(
        &mut doc,
        METHOD_CONTACT_SETS_CREATE,
        &CreateContactSetArgs {
            name: "Gears".into(),
        },
    );
    let cs_id = cs.contact_set.id;
    assert_eq!(
        wire::<_, ContactSetResult>(
            &mut doc,
            METHOD_CONTACT_SETS_ADD_MEMBER,
            &ContactMemberArgs {
                set: cs_id,
                occurrence: a
            }
        )
        .contact_set
        .members
        .unwrap(),
        vec![a]
    );
    assert!(
        wire::<_, ContactSetResult>(
            &mut doc,
            METHOD_CONTACT_SETS_REMOVE_MEMBER,
            &ContactMemberArgs {
                set: cs_id,
                occurrence: a
            }
        )
        .contact_set
        .members
        .is_none()
    );
    assert_eq!(
        query::<_, ContactSetsResult>(&doc, METHOD_CONTACT_SETS_LIST, &json!({}))
            .contact_sets
            .unwrap()
            .len(),
        1
    );
    assert!(
        wire::<_, ContactSolverResult>(
            &mut doc,
            METHOD_CONTACT_SOLVER_SET_ENABLED,
            &ContactSolverEnableArgs { enabled: true }
        )
        .solver
        .enabled
    );
    assert!(
        query::<_, ContactSolverResult>(&doc, METHOD_CONTACT_SOLVER_STATUS, &json!({}))
            .solver
            .enabled
    );
    assert!(
        wire::<_, ContactSetsResult>(
            &mut doc,
            METHOD_CONTACT_SETS_DELETE,
            &ContactSetRef { id: cs_id }
        )
        .contact_sets
        .unwrap()
        .is_empty()
    );

    // DS joints.
    let ds: DSJointResult = wire(
        &mut doc,
        METHOD_DS_JOINTS_ADD,
        &AddDSJointArgs {
            type_: "cylindrical".into(),
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "axis:0".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "axis:1".into(),
            },
        },
    );
    let ds_id = ds.joint.id;
    let ds_upd: DSJointResult = wire(
        &mut doc,
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
        &SetImposedMotionArgs {
            id: ds_id,
            dof_index: 1,
            imposed_motion: "driven".into(),
            value: 2.0,
        },
    );
    assert_eq!(
        ds_upd.joint.degrees_of_freedom.unwrap()[1].imposed_motion,
        "driven"
    );
    assert_eq!(
        query::<_, DSJointsResult>(&doc, METHOD_DS_JOINTS_LIST, &json!({}))
            .joints
            .unwrap()
            .len(),
        1
    );
    assert!(
        wire::<_, DSJointsResult>(
            &mut doc,
            METHOD_DS_JOINTS_DELETE,
            &DeleteDSJointArgs { id: ds_id }
        )
        .joints
        .unwrap()
        .is_empty()
    );

    // Assembly drive preview (rotational + repetition bounce).
    let drive: DriveResult = query(
        &doc,
        METHOD_ASSEMBLY_DRIVE_PREVIEW,
        &DriveJointArgs {
            joint: joint_id,
            settings: DriveSettingsDTO {
                variable: "angular".into(),
                start: 0.0,
                end: 1.0,
                step: 0.5,
                repetition_count: 2,
                repetition_start_end_start: true,
                ..Default::default()
            },
        },
    );
    assert_eq!(drive.frames.unwrap().len(), 6);

    // Raw JSON bridge + error checks.
    assert!(AssemblyCommandSlice::handles_reps_method(
        METHOD_DESIGN_REPS_LIST
    ));
    assert!(AssemblyCommandSlice::reps_tx_label(METHOD_DESIGN_REPS_LIST).is_none());
    assert!(AssemblyCommandSlice::reps_tx_label(METHOD_DESIGN_REPS_CAPTURE).is_some());
    let mut raw_state: Option<String> = None;
    let mut occs = doc.occurrences().to_vec();
    let mut c_vals: Vec<(u64, f64)> = Vec::new();
    let mut j_vals: Vec<(u64, String, u64, f64, f64)> = Vec::new();
    let _ = AssemblyCommandSlice::dispatch_reps_json(
        &mut raw_state,
        &mut occs,
        -1,
        &mut c_vals,
        &mut j_vals,
        METHOD_CONTACT_SETS_CREATE,
        r#"{"name":"Bridge"}"#,
    )
    .unwrap();
    assert!(raw_state.is_some());
    assert!(
        AssemblyCommandSlice::dispatch_query(
            &doc,
            METHOD_ASSEMBLY_DRIVE_PREVIEW,
            r#"{"joint":999,"settings":{"start":0,"end":1,"step":0.5}}"#
        )
        .is_err()
    );
}
