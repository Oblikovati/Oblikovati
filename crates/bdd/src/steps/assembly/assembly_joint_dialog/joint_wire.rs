// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire calls that create, update and drive assembly joints for the joint steps (#4302).

use super::latest_joint;
use crate::{
    driver::WireCaller,
    steps::assembly::helpers::{list_occurrences, record_wire},
    world::BddWorld,
};
use oblikovati_api::{
    client::Client,
    wire::{
        AddJointArgs, AssemblyJointResult, ConstraintGeomRef, DriveJointArgs, DriveResult,
        DriveSettingsDTO, JointInfo, JointLimits, METHOD_ASSEMBLY_DRIVE_PREVIEW,
        METHOD_ASSEMBLY_JOINTS_ADD_BALL, METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        METHOD_ASSEMBLY_JOINTS_ADD_PLANAR, METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL, METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        METHOD_ASSEMBLY_JOINTS_SET_FLIP, METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
        METHOD_ASSEMBLY_JOINTS_SET_STATE, SetJointFlipArgs, SetJointLimitsArgs, SetJointStateArgs,
    },
};

type JointAddInvoker =
    fn(&Client<&WireCaller>, &AddJointArgs) -> Result<AssemblyJointResult, oblikovati_api::Error>;

const JOINT_ADD_ROUTES: &[(&str, &str, JointAddInvoker)] = &[
    (
        "Rotational",
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        |c, a| c.assembly_joints().add_rotational(a),
    ),
    ("Slider", METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, |c, a| {
        c.assembly_joints().add_slider(a)
    }),
    (
        "Cylindrical",
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        |c, a| c.assembly_joints().add_cylindrical(a),
    ),
    ("Planar", METHOD_ASSEMBLY_JOINTS_ADD_PLANAR, |c, a| {
        c.assembly_joints().add_planar(a)
    }),
    ("Ball", METHOD_ASSEMBLY_JOINTS_ADD_BALL, |c, a| {
        c.assembly_joints().add_ball(a)
    }),
];

fn joint_add_route(kind: &str) -> (&'static str, JointAddInvoker) {
    JOINT_ADD_ROUTES
        .iter()
        .find(|(name, _, _)| *name == kind)
        .map_or(
            (METHOD_ASSEMBLY_JOINTS_ADD_RIGID, |c, a| {
                c.assembly_joints().add_rigid(a)
            }),
            |(_, method, invoke)| (*method, *invoke),
        )
}

fn build_joint_args(world: &BddWorld, gap: f64) -> AddJointArgs {
    let occs = list_occurrences(world);
    let b = occs.first().expect("first occurrence").id;
    let a = occs.get(1).map_or(b, |o| o.id);
    AddJointArgs {
        a: ConstraintGeomRef {
            occurrence: a,
            entity: "Center Point".into(),
        },
        b: ConstraintGeomRef {
            occurrence: b,
            entity: "Center Point".into(),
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
    let (method, invoke) = joint_add_route(kind);
    record_wire(world, method);
    let client = world.client().expect("wire client");
    let res = invoke(&client, &args).unwrap_or_else(|e| panic!("{method} failed: {e}"));
    world
        .assembly
        .relationship_names
        .push(res.joint.name.clone());
    res.joint
}

#[cfg(test)]
pub(super) fn joint_add_method(kind: &str) -> &'static str {
    joint_add_route(kind).0
}

pub(in crate::steps::assembly) fn update_joint_state_wire(
    world: &mut BddWorld,
    args: SetJointStateArgs,
) -> JointInfo {
    record_wire(world, METHOD_ASSEMBLY_JOINTS_SET_STATE);
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_state(&args)
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_JOINTS_SET_STATE} should succeed: {e}"))
        .joint
}

pub(in crate::steps::assembly) fn update_joint_limits_wire(
    world: &mut BddWorld,
    limits: JointLimits,
) -> JointInfo {
    let id = latest_joint(world).id;
    record_wire(world, METHOD_ASSEMBLY_JOINTS_SET_LIMITS);
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_limits(&SetJointLimitsArgs { id, limits })
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_JOINTS_SET_LIMITS} should succeed: {e}"))
        .joint
}

pub(in crate::steps::assembly) fn toggle_joint_flip_wire(world: &mut BddWorld) -> JointInfo {
    let joint = latest_joint(world);
    record_wire(world, METHOD_ASSEMBLY_JOINTS_SET_FLIP);
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_flip(&SetJointFlipArgs {
            id: joint.id,
            flip: !joint.flip,
        })
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_JOINTS_SET_FLIP} should succeed: {e}"))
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
    record_wire(world, METHOD_ASSEMBLY_DRIVE_PREVIEW);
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
        .unwrap_or_else(|e| panic!("{METHOD_ASSEMBLY_DRIVE_PREVIEW} should succeed: {e}"))
}
