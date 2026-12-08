// SPDX-License-Identifier: GPL-2.0-only
//! Helpers, fixture staging, and typed action dispatch for `assembly/assembly-joint-dialog`.
use super::super::*;
use oblikovati_gui::{
    GuiAssemblyConstraintState, GuiAssemblyJointAction, GuiAssemblyJointState,
    GuiJointConflictSnapshot, GuiJointDiagnoseSnapshot, GuiJointDialogSnapshot,
    GuiJointDriveSnapshot, GuiJointModifySnapshot, GuiJointPromptSnapshot, GuiRelationshipEntry,
};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_joint::{AssemblyJointType, JointOriginRef};
use std::fs;

pub(in super::super) fn dispatch(world: &mut ApplicationWorld, action: GuiAssemblyJointAction) {
    let _ = world
        .app()
        .owner
        .assembly_joint_from_gui(action)
        .expect("assembly joint action should succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn aj_state(world: &mut ApplicationWorld) -> GuiAssemblyJointState {
    world
        .state()
        .assembly_joint
        .expect("expected assembly_joint state")
}

pub(super) fn ac_state(world: &mut ApplicationWorld) -> GuiAssemblyConstraintState {
    world
        .state()
        .assembly_constraint
        .expect("expected assembly_constraint state")
}

pub(super) fn dialog_snap(world: &mut ApplicationWorld) -> GuiJointDialogSnapshot {
    aj_state(world)
        .dialog
        .expect("expected open Place/Edit Joint dialog")
}

pub(super) fn drive_snap(world: &mut ApplicationWorld) -> GuiJointDriveSnapshot {
    aj_state(world)
        .drive
        .expect("expected open Joint Drive dialog")
}

pub(super) fn modify_snap(world: &mut ApplicationWorld) -> GuiJointModifySnapshot {
    aj_state(world)
        .modify
        .expect("expected open Joint Modify toolbar")
}

pub(super) fn prompt_snap(world: &mut ApplicationWorld) -> GuiJointPromptSnapshot {
    aj_state(world)
        .prompt
        .expect("expected open Joint confirmation prompt")
}

pub(super) fn conflict_snap(world: &mut ApplicationWorld) -> GuiJointConflictSnapshot {
    aj_state(world)
        .conflict
        .expect("expected open Joint conflict warning")
}

pub(super) fn diagnose_snap(world: &mut ApplicationWorld) -> GuiJointDiagnoseSnapshot {
    aj_state(world)
        .diagnose
        .expect("expected open Relationship Conflict Analysis window")
}

pub(super) fn stage_and_open_two_ungrounded(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for two-occurrences-ungrounded");
    let asm_dst = scratch.path().join("two-occurrences-ungrounded.oad");
    let ext_dir = scratch.path().join("extrusion");
    fs::create_dir_all(&ext_dir).expect("create extrusion dir");
    fs::copy(
        root.join("fixtures/cad/two-occurrences-ungrounded.oad"),
        &asm_dst,
    )
    .expect("copy two-occurrences-ungrounded.oad");
    fs::copy(
        root.join("fixtures/cad/extrusion/extrusion-rect-8mm.opd"),
        ext_dir.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy extrusion-rect-8mm.opd");
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    world.open_fixture(&asm_dst);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn stage_and_open_rigid_separated(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for rigid-assembly-separated");
    let asm_dst = scratch
        .path()
        .join("rigid-assembly-separated-relative-candidate.oad");
    let ext_dir = scratch.path().join("extrusion");
    fs::create_dir_all(&ext_dir).expect("create extrusion dir");
    fs::copy(
        root.join("fixtures/cad/rigid-assembly-separated-relative-candidate.oad"),
        &asm_dst,
    )
    .expect("copy rigid-assembly-separated-relative-candidate.oad");
    fs::copy(
        root.join("fixtures/cad/extrusion/extrusion-rect-8mm.opd"),
        ext_dir.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy extrusion-rect-8mm.opd");
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    world.open_fixture(&asm_dst);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn occurrence_names(world: &mut ApplicationWorld) -> (String, String) {
    let state = world.state();
    let occs = &state
        .browser
        .as_ref()
        .expect("assembly browser")
        .occurrences;
    assert!(occs.len() >= 2, "expected at least 2 occurrences");
    (occs[0].name.clone(), occs[1].name.clone())
}

pub(in super::super) fn last_joint(world: &mut ApplicationWorld) -> GuiRelationshipEntry {
    ac_state(world)
        .relationships
        .into_iter()
        .rev()
        .find(|r| r.kind.is_joint())
        .expect("expected at least one joint relationship")
}

pub(in super::super) fn create_joint_movable_to_grounded(
    world: &mut ApplicationWorld,
    joint_type: AssemblyJointType,
) {
    let (grounded, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(world, GuiAssemblyJointAction::SelectType(joint_type));
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [0.0, 0.0, 8.0])),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
    dispatch(world, GuiAssemblyJointAction::Accept);
}

pub(in super::super) fn create_rigid_corner_joint(world: &mut ApplicationWorld) {
    let (grounded, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rigid),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [0.0, 0.0, 8.0])),
    );
    dispatch(world, GuiAssemblyJointAction::Accept);
}

pub(super) fn seed_rigid_origin_replacement_conflict(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_rigid_corner_joint(world);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::SetGapText("-5 mm".into()));
    dispatch(world, GuiAssemblyJointAction::Accept);
    let (grounded, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rigid),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [0.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
    dispatch(world, GuiAssemblyJointAction::SetGapText("-5 mm".into()));
    dispatch(world, GuiAssemblyJointAction::Accept);
    if aj_state(world).conflict.is_some() {
        dispatch(
            world,
            GuiAssemblyJointAction::ConflictChoice(oblikovati_gui::GuiJointConflictChoice::Accept),
        );
    }
}

pub(super) fn parse_signed_number(raw: &str) -> f64 {
    let cleaned = raw
        .trim()
        .replace("minus ", "-")
        .replace("degrees", "")
        .replace("degree", "")
        .replace("deg", "")
        .replace("mm", "");
    cleaned
        .trim()
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("expected numeric value in {raw:?}"))
}

pub(super) fn assert_value_eq(actual_text: &str, expected: f64) {
    let actual = parse_signed_number(actual_text);
    assert!(
        (actual - expected).abs() < 1e-2,
        "expected {expected} but got {actual_text:?} ({actual})"
    );
}

pub(super) fn joint_kind_from_name(name: &str) -> AssemblyRelationshipKind {
    match name.trim().to_ascii_lowercase().as_str() {
        "rigid" => AssemblyRelationshipKind::Rigid,
        "rotational" => AssemblyRelationshipKind::Rotational,
        "slider" => AssemblyRelationshipKind::Slider,
        "cylindrical" => AssemblyRelationshipKind::Cylindrical,
        "planar" => AssemblyRelationshipKind::Planar,
        "ball" => AssemblyRelationshipKind::Ball,
        other => panic!("unknown joint kind {other:?}"),
    }
}
