// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `assembly/common-relationship-suppression`.

use super::assembly_constraint_dialog::{
    ac_state, create_origin_constraint, dispatch_constraint, last_relationship,
};
use super::assembly_joint_dialog::{
    aj_state, create_joint_movable_to_grounded, dispatch_joint, last_joint,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintMode, GuiAssemblyJointAction, GuiJointMode,
    GuiRelationshipEntry,
};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_joint::AssemblyJointType;

const EDIT_CONSTRAINT_TITLE: &str = "Edit Constraint";
const EDIT_JOINT_TITLE: &str = "Edit Joint";

pub(super) fn is_common_relationship_suppression_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with(
            "features/assembly/common-relationship-suppression/common-relationship-suppression.feature",
        )
    })
}

fn active_relationship(world: &mut ApplicationWorld) -> GuiRelationshipEntry {
    ac_state(world)
        .relationships
        .into_iter()
        .rfind(|r| {
            matches!(
                r.kind,
                AssemblyRelationshipKind::Ball | AssemblyRelationshipKind::Flush
            )
        })
        .expect("expected active Ball joint or Flush constraint relationship")
}

fn open_relationship_editor(world: &mut ApplicationWorld) {
    let rel = active_relationship(world);
    if rel.kind.is_joint() {
        dispatch_joint(world, GuiAssemblyJointAction::OpenEdit(rel.id));
        let dialog = aj_state(world)
            .dialog
            .expect("expected Edit Joint dialog to be open");
        assert_eq!(dialog.mode, GuiJointMode::Edit(rel.id));
        assert!(
            diagnostics::window_geometry(EDIT_JOINT_TITLE).is_some(),
            "expected Edit Joint native window to be rendered"
        );
    } else {
        dispatch_constraint(world, GuiAssemblyConstraintAction::OpenEdit(rel.id));
        let dialog = ac_state(world)
            .dialog
            .expect("expected Edit Constraint dialog to be open");
        assert_eq!(dialog.mode, GuiAssemblyConstraintMode::Edit(rel.id));
        assert!(
            diagnostics::window_geometry(EDIT_CONSTRAINT_TITLE).is_some(),
            "expected Edit Constraint native window to be rendered"
        );
    }
}

pub(super) fn handle_suppress_unchecked(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_suppression_feature(world) {
        return false;
    }
    let rel = active_relationship(world);
    assert!(
        !rel.suppressed,
        "expected relationship {} to be unsuppressed in browser state",
        rel.name
    );
    if let Some(dialog) = aj_state(world).dialog {
        assert!(!dialog.suppress, "expected Edit Joint Suppress unchecked");
        return true;
    }
    if let Some(dialog) = ac_state(world).dialog {
        assert!(
            !dialog.suppress,
            "expected Edit Constraint Suppress unchecked"
        );
        return true;
    }
    panic!("expected Edit Joint or Edit Constraint dialog open when verifying Suppress unchecked");
}

#[given("the first occurrence is grounded and the second occurrence is movable")]
fn given_first_grounded_second_movable(world: &mut ApplicationWorld) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(
        browser.occurrences.len(),
        2,
        "expected two component occurrences in the assembly"
    );
    assert!(
        browser.occurrences[0].grounded,
        "expected first occurrence {} to be grounded",
        browser.occurrences[0].name
    );
    assert!(
        !browser.occurrences[1].grounded,
        "expected second occurrence {} to be movable (ungrounded)",
        browser.occurrences[1].name
    );
}

#[given(
    regex = r#"^the user creates a (Ball joint|Flush constraint) using (.+) and suppresses it in-session$"#
)]
fn given_create_and_suppress_relationship(
    world: &mut ApplicationWorld,
    relationship: String,
    references: String,
) {
    match relationship.as_str() {
        "Ball joint" => {
            assert_eq!(
                references,
                "a selectable origin on each of the two occurrences"
            );
            create_joint_movable_to_grounded(world, AssemblyJointType::Ball);
            let joint = last_joint(world);
            assert_eq!(joint.kind, AssemblyRelationshipKind::Ball);
            dispatch_joint(world, GuiAssemblyJointAction::ToggleSuppress(joint.id));
            let suppressed = last_joint(world);
            assert!(
                suppressed.suppressed,
                "expected Ball joint to be suppressed in-session"
            );
        }
        "Flush constraint" => {
            assert_eq!(
                references,
                "the assembly and one occurrence's YZ origin planes"
            );
            create_origin_constraint(world, 0, 1, "YZ Plane", "0 mm");
            let rel = last_relationship(world);
            assert_eq!(rel.kind, AssemblyRelationshipKind::Flush);
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::SetSuppressed {
                    id: rel.id,
                    suppressed: true,
                },
            );
            let suppressed = last_relationship(world);
            assert!(
                suppressed.suppressed,
                "expected Flush constraint to be suppressed in-session"
            );
        }
        other => panic!("unexpected relationship: {other}"),
    }
}

#[given(regex = r#"^the suppressed (Ball joint|Flush constraint) is listed in the browser$"#)]
fn given_suppressed_relationship_listed(world: &mut ApplicationWorld, relationship: String) {
    let expected_kind = match relationship.as_str() {
        "Ball joint" => AssemblyRelationshipKind::Ball,
        "Flush constraint" => AssemblyRelationshipKind::Flush,
        other => panic!("unexpected relationship: {other}"),
    };
    let rel = active_relationship(world);
    assert_eq!(
        rel.kind, expected_kind,
        "expected suppressed {relationship} in browser"
    );
    assert!(
        rel.suppressed,
        "expected {relationship} {} to be suppressed",
        rel.name
    );
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert!(
        !browser.occurrences.is_empty(),
        "expected assembly browser occurrences to be listed"
    );
}

#[when("the user opens its editor")]
fn when_user_opens_its_editor(world: &mut ApplicationWorld) {
    open_relationship_editor(world);
}

#[then("Suppress is checked")]
fn then_suppress_is_checked(world: &mut ApplicationWorld) {
    if diagnostics::command_popup_open() {
        super::common_occurrence_context_menu::assert_command_checked(world, "Suppress", true);
        return;
    }
    if let Some(dialog) = aj_state(world).dialog {
        assert!(dialog.suppress, "expected Edit Joint Suppress checked");
        return;
    }
    if let Some(dialog) = ac_state(world).dialog {
        assert!(dialog.suppress, "expected Edit Constraint Suppress checked");
        return;
    }
    panic!("expected occurrence context menu, Edit Joint, or Edit Constraint dialog to be open");
}

#[when("the user clears Suppress and confirms the editor")]
fn when_user_clears_suppress_and_confirms(world: &mut ApplicationWorld) {
    if aj_state(world).dialog.is_some() {
        dispatch_joint(world, GuiAssemblyJointAction::SetSuppress(false));
        dispatch_joint(world, GuiAssemblyJointAction::Accept);
    } else if ac_state(world).dialog.is_some() {
        dispatch_constraint(world, GuiAssemblyConstraintAction::SetSuppress(false));
        dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
    } else {
        panic!("expected Edit Joint or Edit Constraint dialog open before clearing Suppress");
    }
}

#[then("the editor closes and the relationship remains in the browser")]
fn then_editor_closes_and_relationship_remains(world: &mut ApplicationWorld) {
    assert!(
        ac_state(world).dialog.is_none(),
        "expected Edit Constraint dialog closed"
    );
    assert!(
        aj_state(world).dialog.is_none(),
        "expected Edit Joint dialog closed"
    );
    assert!(
        diagnostics::window_geometry(EDIT_CONSTRAINT_TITLE).is_none(),
        "expected Edit Constraint native window closed"
    );
    assert!(
        diagnostics::window_geometry(EDIT_JOINT_TITLE).is_none(),
        "expected Edit Joint native window closed"
    );
    let rel = active_relationship(world);
    assert!(
        !rel.suppressed,
        "expected relationship {} to be unsuppressed after confirming editor",
        rel.name
    );
}

#[when("the user reopens the relationship editor or its context menu")]
fn when_user_reopens_editor_or_context_menu(world: &mut ApplicationWorld) {
    open_relationship_editor(world);
}
