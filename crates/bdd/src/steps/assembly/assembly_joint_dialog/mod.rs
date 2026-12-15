// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-joint-dialog` (#4302).

mod steps_browser;
mod steps_given;
mod steps_then;
mod steps_then_drive_modify;
mod steps_then_viewport;
mod steps_when;
mod steps_when_drive_modify;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, record_wire,
        right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddJointArgs, ConstraintGeomRef, DriveJointArgs, DriveResult, DriveSettingsDTO, JointInfo,
        JointLimits, SetJointFlipArgs, SetJointLimitsArgs, SetJointStateArgs,
    },
};

pub(super) fn list_joints(world: &BddWorld) -> Vec<JointInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default()
}

pub(super) fn latest_joint(world: &BddWorld) -> JointInfo {
    list_joints(world)
        .pop()
        .expect("expected at least one assembly joint via wire API")
}

pub(super) fn latest_joint_name(world: &BddWorld) -> String {
    latest_joint(world).name
}

pub(super) fn assert_close(got: f64, expected: f64, label: &str) {
    assert!(
        (got - expected).abs() < 1e-2,
        "expected {label} ≈ {expected}, got {got}"
    );
}

pub(super) fn joint_supports_angular(kind: &str) -> bool {
    matches!(
        kind.to_ascii_lowercase().as_str(),
        "rotational" | "cylindrical" | "planar" | "ball"
    )
}

pub(super) fn joint_supports_linear(kind: &str) -> bool {
    matches!(
        kind.to_ascii_lowercase().as_str(),
        "slider" | "cylindrical" | "planar"
    )
}

pub(super) fn joint_supports_drive(kind: &str) -> bool {
    matches!(
        kind.to_ascii_lowercase().as_str(),
        "rotational" | "slider" | "cylindrical"
    )
}

pub(super) fn joint_supports_modify(kind: &str) -> bool {
    !kind.eq_ignore_ascii_case("ball")
}

pub(super) fn replace_field_text(world: &mut BddWorld, field: &str, text: &str) {
    click_widget_live(world, field);
    world.tap_key("BackSpace").expect("clear field text");
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {field:?}: {e}"));
}

pub(super) fn open_place_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Joint");
    wait_for_widget(world, "Place Joint");
    world.assembly.active_dialog = Some("Place Joint".into());
}

pub(super) fn open_edit_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let name = latest_joint_name(world);
    right_click_widget_live(world, &name);
    click_widget_live(world, "Edit");
    wait_for_widget(world, "Edit Joint");
    world.assembly.active_dialog = Some("Edit Joint".into());
}

pub(super) fn open_drive_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let name = latest_joint_name(world);
    right_click_widget_live(world, &name);
    click_widget_live(world, "Drive");
    wait_for_widget(world, "Drive Joint");
    world.assembly.active_dialog = Some("Drive Joint".into());
}

pub(super) fn open_modify_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let name = latest_joint_name(world);
    right_click_widget_live(world, &name);
    click_widget_live(world, "Modify");
    wait_for_widget(world, "Modify Joint");
    world.assembly.active_dialog = Some("Modify Joint".into());
}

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

pub(super) fn add_joint_wire(world: &mut BddWorld, kind: &str, gap: f64) -> JointInfo {
    let args = build_joint_args(world, gap);
    let method = match kind {
        "Rotational" => "assemblyJoints.addRotational",
        "Slider" => "assemblyJoints.addSlider",
        "Cylindrical" => "assemblyJoints.addCylindrical",
        "Planar" => "assemblyJoints.addPlanar",
        "Ball" => "assemblyJoints.addBall",
        _ => "assemblyJoints.addRigid",
    };
    record_wire(world, method);
    let client = world.client().expect("wire client");
    let joints = client.assembly_joints();
    let res = match kind {
        "Rotational" => joints.add_rotational(&args),
        "Slider" => joints.add_slider(&args),
        "Cylindrical" => joints.add_cylindrical(&args),
        "Planar" => joints.add_planar(&args),
        "Ball" => joints.add_ball(&args),
        _ => joints.add_rigid(&args),
    }
    .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    world
        .assembly
        .relationship_names
        .push(res.joint.name.clone());
    res.joint
}

pub(super) fn update_joint_state_wire(world: &mut BddWorld, args: SetJointStateArgs) -> JointInfo {
    record_wire(world, "assemblyJoints.setState");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_state(&args)
        .expect("assemblyJoints.setState should succeed")
        .joint
}

pub(super) fn update_joint_limits_wire(world: &mut BddWorld, limits: JointLimits) -> JointInfo {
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

pub(super) fn toggle_joint_flip_wire(world: &mut BddWorld) -> JointInfo {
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

pub(super) fn preview_joint_drive_wire(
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
