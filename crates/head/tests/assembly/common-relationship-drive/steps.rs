// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-relationship-drive`.

use super::assembly_constraint_dialog::{ac_state, create_origin_constraint, dispatch_constraint};
use super::assembly_joint_dialog::{aj_state, dispatch_joint, last_joint};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAssemblyConstraintAction, GuiAssemblyJointAction, GuiRelationshipEntry};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{DriveIncrementMode, DriveRepetitionMode};
use oblikovati_model::assembly_joint::AssemblyJointType;

const JOINT_DRIVE_TITLE: &str = "Drive Joint";

pub(super) fn is_common_relationship_drive_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with("features/assembly/common-relationship-drive/common-relationship-drive.feature")
    })
}

fn active_drive_relationship(world: &mut ApplicationWorld) -> GuiRelationshipEntry {
    ac_state(world)
        .relationships
        .into_iter()
        .rfind(|r| {
            matches!(
                r.kind,
                AssemblyRelationshipKind::Rotational | AssemblyRelationshipKind::Flush
            )
        })
        .expect("expected active Rotational joint or Flush constraint")
}

fn constraint_drive_title(relationship_name: &str) -> String {
    format!("Drive ({relationship_name})###Drive")
}

pub(super) fn handle_drive_minimize_checked(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_drive_feature(world) {
        return false;
    }
    if let Some(d) = aj_state(world).drive {
        assert!(
            d.minimize_during_recording,
            "expected Minimize dialog during recording checked on Joint Drive"
        );
        return true;
    }
    if let Some(d) = ac_state(world).drive {
        assert!(
            d.minimize_during_recording,
            "expected Minimize dialog during recording checked on Constraint Drive"
        );
        return true;
    }
    panic!("expected Drive dialog to be open");
}

pub(super) fn handle_expand_drive(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_drive_feature(world) {
        return false;
    }
    if aj_state(world).drive.is_some() {
        dispatch_joint(world, GuiAssemblyJointAction::DriveSetExpanded(true));
        return true;
    }
    if ac_state(world).drive.is_some() {
        dispatch_constraint(world, GuiAssemblyConstraintAction::DriveSetExpanded(true));
        return true;
    }
    panic!("expected Drive dialog open before expanding");
}

pub(super) fn handle_drive_expanded_controls(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_drive_feature(world) {
        return false;
    }
    if let Some(d) = aj_state(world).drive {
        assert!(d.expanded, "expected Joint Drive window expanded");
        assert!(
            !d.drive_adaptivity && !d.collision_detection,
            "expected Drive Adaptivity and Collision Detection checkboxes available"
        );
        assert!(matches!(
            d.increment_mode,
            DriveIncrementMode::AmountOfValue | DriveIncrementMode::TotalSteps
        ));
        assert!(matches!(
            d.repetition_mode,
            DriveRepetitionMode::StartEnd | DriveRepetitionMode::StartEndStart
        ));
        assert!(
            !d.avi_rate_text.is_empty(),
            "expected AVI rate field populated on Joint Drive"
        );
        return true;
    }
    if let Some(d) = ac_state(world).drive {
        assert!(d.expanded, "expected Constraint Drive window expanded");
        assert!(
            !d.drive_adaptivity && !d.collision_detection,
            "expected Drive Adaptivity and Collision Detection checkboxes available"
        );
        assert!(matches!(
            d.increment_mode,
            DriveIncrementMode::AmountOfValue | DriveIncrementMode::TotalSteps
        ));
        assert!(matches!(
            d.repetition_mode,
            DriveRepetitionMode::StartEnd | DriveRepetitionMode::StartEndStart
        ));
        assert!(
            !d.avi_rate_text.is_empty(),
            "expected AVI rate field populated on Constraint Drive"
        );
        return true;
    }
    panic!("expected expanded Drive dialog to be open");
}

pub(super) fn handle_cancel_drive(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_drive_feature(world) {
        return false;
    }
    if aj_state(world).drive.is_some() {
        dispatch_joint(world, GuiAssemblyJointAction::DriveCancel);
        return true;
    }
    if ac_state(world).drive.is_some() {
        dispatch_constraint(world, GuiAssemblyConstraintAction::DriveCancel);
        return true;
    }
    false
}

#[given(
    "the user creates a Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_flush_yz(world: &mut ApplicationWorld) {
    create_origin_constraint(world, 0, 1, "YZ Plane", "0.000 mm");
}

#[given(
    regex = r#"^the resulting (rotational joint|Flush constraint) is active and has a driveable parameter$"#
)]
fn given_resulting_relationship_driveable(world: &mut ApplicationWorld, relationship: String) {
    match relationship.as_str() {
        "rotational joint" => {
            let joint = last_joint(world);
            assert_eq!(joint.kind, AssemblyRelationshipKind::Rotational);
            assert!(!joint.suppressed, "expected active rotational joint");
            assert!(
                AssemblyJointType::Rotational.supports_drive(),
                "expected rotational joint to have a driveable parameter"
            );
        }
        "Flush constraint" => {
            let rel = active_drive_relationship(world);
            assert_eq!(rel.kind, AssemblyRelationshipKind::Flush);
            assert!(!rel.suppressed, "expected active Flush constraint");
        }
        other => panic!("unexpected relationship: {other}"),
    }
}

#[when("the user chooses Drive from the relationship context menu")]
fn when_choose_drive_from_relationship_context_menu(world: &mut ApplicationWorld) {
    let rel = active_drive_relationship(world);
    if rel.kind.is_joint() {
        dispatch_joint(world, GuiAssemblyJointAction::OpenDrive(rel.id));
    } else {
        dispatch_constraint(world, GuiAssemblyConstraintAction::OpenDrive(rel.id));
    }
}

#[then(
    "the Drive window identifies the relationship and shows the current Position, Start, End and Pause Delay"
)]
fn then_drive_identifies_relationship_and_fields(world: &mut ApplicationWorld) {
    let rel = active_drive_relationship(world);
    if rel.kind.is_joint() {
        let d = aj_state(world)
            .drive
            .expect("expected Joint Drive dialog open");
        assert_eq!(d.relationship_name, rel.name);
        assert!(!d.position_text.is_empty());
        assert!(!d.start_text.is_empty());
        assert!(!d.end_text.is_empty());
        assert!(!d.pause_delay_text.is_empty());
        assert!(
            diagnostics::window_geometry(JOINT_DRIVE_TITLE).is_some(),
            "expected native Joint Drive window rendered"
        );
    } else {
        let d = ac_state(world)
            .drive
            .expect("expected Constraint Drive dialog open");
        assert_eq!(d.relationship_name, rel.name);
        assert!(!d.parameter_name.is_empty());
        assert!(!d.position_text.is_empty());
        assert!(!d.start_text.is_empty());
        assert!(!d.end_text.is_empty());
        assert!(!d.pause_delay_text.is_empty());
        let title = constraint_drive_title(&d.relationship_name);
        assert!(
            diagnostics::window_geometry(&title).is_some(),
            "expected native Constraint Drive window {title:?} rendered"
        );
    }
}

#[then("playback and position transport controls are available")]
fn then_drive_transport_controls_available(world: &mut ApplicationWorld) {
    let rel = active_drive_relationship(world);
    if rel.kind.is_joint() {
        let d = aj_state(world)
            .drive
            .expect("expected Joint Drive dialog open");
        assert!(
            !d.available_parameters.is_empty(),
            "expected driveable parameter for playback transport"
        );
        assert!(diagnostics::window_geometry(JOINT_DRIVE_TITLE).is_some());
    } else {
        let d = ac_state(world)
            .drive
            .expect("expected Constraint Drive dialog open");
        assert!(
            diagnostics::window_geometry(&constraint_drive_title(&d.relationship_name)).is_some()
        );
    }
}

#[then("OK, Cancel and an expansion control are visible")]
fn then_drive_ok_cancel_expander_visible(world: &mut ApplicationWorld) {
    let rel = active_drive_relationship(world);
    if rel.kind.is_joint() {
        let d = aj_state(world)
            .drive
            .expect("expected Joint Drive dialog open");
        assert!(
            !d.expanded,
            "expected expansion control collapsed initially"
        );
        assert!(
            diagnostics::window_geometry(JOINT_DRIVE_TITLE).is_some(),
            "expected native Joint Drive window with OK, Cancel, and expansion control"
        );
    } else {
        let d = ac_state(world)
            .drive
            .expect("expected Constraint Drive dialog open");
        assert!(
            !d.expanded,
            "expected expansion control collapsed initially"
        );
        let title = constraint_drive_title(&d.relationship_name);
        assert!(
            diagnostics::window_geometry(&title).is_some(),
            "expected native Constraint Drive window with OK, Cancel, and expansion control"
        );
    }
}

#[then("the Drive window closes and the relationship remains in the assembly browser")]
fn then_drive_closes_and_relationship_remains(world: &mut ApplicationWorld) {
    assert!(
        aj_state(world).drive.is_none(),
        "expected Joint Drive dialog closed after cancel"
    );
    assert!(
        ac_state(world).drive.is_none(),
        "expected Constraint Drive dialog closed after cancel"
    );
    let rel = active_drive_relationship(world);
    if rel.kind.is_joint() {
        assert!(
            diagnostics::window_geometry(JOINT_DRIVE_TITLE).is_none(),
            "expected native Joint Drive window closed"
        );
    } else {
        let title = constraint_drive_title(&rel.name);
        assert!(
            diagnostics::window_geometry(&title).is_none(),
            "expected native Constraint Drive window closed"
        );
    }
    assert!(
        !rel.suppressed,
        "expected {} to remain active in the assembly browser",
        rel.name
    );
}
