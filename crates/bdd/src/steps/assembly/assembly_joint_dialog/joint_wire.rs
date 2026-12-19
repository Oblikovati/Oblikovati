// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire calls that create, update and drive assembly joints for the joint steps (#4302).

use super::latest_joint;
use crate::{
    steps::assembly::helpers::{list_occurrences, record_wire},
    world::BddWorld,
};
use oblikovati_api::wire::{
    AddJointArgs, ConstraintGeomRef, DriveJointArgs, DriveResult, DriveSettingsDTO, JointInfo,
    JointLimits, SetJointFlipArgs, SetJointLimitsArgs, SetJointStateArgs,
};

fn build_joint_args(world: &BddWorld, gap: f64) -> AddJointArgs {
    let occs = list_occurrences(world);
    let b = occs.first().expect("first occurrence").id;
    let a = occs.get(1).map_or(b, |o| o.id);
    AddJointArgs {
        a: ConstraintGeomRef {
            occurrence: a,
            entity: "Corner:0,0,8".into(),
        },
        b: ConstraintGeomRef {
            occurrence: b,
            entity: "Corner:0,0,8".into(),
        },
        flip: false,
        gap,
    }
}

pub(in crate::steps::assembly) fn add_joint_wire(
    world: &mut BddWorld,
    kind: &str,
    gap: f64,
) -> JointInfo {
    let args = build_joint_args(world, gap);
    let method = joint_add_method(kind);
    record_wire(world, method);
    let res =
        invoke_add_joint(world, kind, &args).unwrap_or_else(|e| panic!("{method} failed: {e}"));
    world
        .assembly
        .relationship_names
        .push(res.joint.name.clone());
    res.joint
}

pub(super) fn joint_add_method(kind: &str) -> &'static str {
    match kind {
        "Rotational" => "assemblyJoints.addRotational",
        "Slider" => "assemblyJoints.addSlider",
        "Cylindrical" => "assemblyJoints.addCylindrical",
        "Planar" => "assemblyJoints.addPlanar",
        "Ball" => "assemblyJoints.addBall",
        _ => "assemblyJoints.addRigid",
    }
}

fn invoke_add_joint(
    world: &BddWorld,
    kind: &str,
    args: &AddJointArgs,
) -> Result<oblikovati_api::wire::AssemblyJointResult, oblikovati_api::Error> {
    let client = world.client().expect("wire client");
    let joints = client.assembly_joints();
    match kind {
        "Rotational" => joints.add_rotational(args),
        "Slider" => joints.add_slider(args),
        "Cylindrical" => joints.add_cylindrical(args),
        "Planar" => joints.add_planar(args),
        "Ball" => joints.add_ball(args),
        _ => joints.add_rigid(args),
    }
}

pub(in crate::steps::assembly) fn update_joint_state_wire(
    world: &mut BddWorld,
    args: SetJointStateArgs,
) -> JointInfo {
    record_wire(world, "assemblyJoints.setState");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_state(&args)
        .expect("assemblyJoints.setState should succeed")
        .joint
}

pub(in crate::steps::assembly) fn update_joint_limits_wire(
    world: &mut BddWorld,
    limits: JointLimits,
) -> JointInfo {
    let id = latest_joint(world).id;
    record_wire(world, "assemblyJoints.setLimits");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_limits(&SetJointLimitsArgs { id, limits })
        .expect("assemblyJoints.setLimits should succeed")
        .joint
}

pub(in crate::steps::assembly) fn toggle_joint_flip_wire(world: &mut BddWorld) -> JointInfo {
    let joint = latest_joint(world);
    record_wire(world, "assemblyJoints.setFlip");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_flip(&SetJointFlipArgs {
            id: joint.id,
            flip: !joint.flip,
        })
        .expect("assemblyJoints.setFlip should succeed")
        .joint
}

pub(in crate::steps::assembly) fn preview_joint_drive_wire(
    world: &mut BddWorld,
    variable: &str,
    start: f64,
    end: f64,
    step: f64,
) -> DriveResult {
    let id = latest_joint(world).id;
    record_wire(world, "assemblyDrive.preview");
    world
        .client()
        .expect("wire client")
        .assembly_drive()
        .preview(&DriveJointArgs {
            joint: id,
            settings: DriveSettingsDTO {
                variable: variable.into(),
                start,
                end,
                step,
                repetition_count: 1,
                repetition_start_end_start: false,
                collision_detection: false,
            },
        })
        .expect("assemblyDrive.preview should succeed")
}
