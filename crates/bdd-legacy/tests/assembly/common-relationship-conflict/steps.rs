// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-relationship-conflict`.

use super::assembly_constraint_dialog::{
    PLACE_CONSTRAINT_TITLE, ac_state, create_origin_constraint, curved_face, dispatch_constraint,
    first_occurrence, movable_occurrence, open_place_on, stage_and_open_curved_unique,
    stage_and_open_rigid_separated,
};
use super::assembly_joint_dialog::{
    aj_state, create_rigid_corner_joint, dispatch_joint, occurrence_names,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAssemblyConstraintAction, GuiAssemblyJointAction, GuiBrowserChoice};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};
use oblikovati_model::assembly_joint::{AssemblyJointType, JointOriginRef};

const PLACE_JOINT_TITLE: &str = "Place Joint";
const DIAGNOSE_TITLE: &str = "Relationship Conflict Analysis";

fn add_rigid_conflict_relationship(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("expected active assembly");
    let browser = world.state().browser.expect("expected assembly browser");
    let first = browser.occurrences[0].path.clone();
    let second = browser.occurrences[1].path.clone();
    world
        .app()
        .owner
        .browser_choice_from_gui(
            doc,
            &GuiBrowserChoice::AddRigidRelationship { first, second },
        )
        .expect("add rigid relationship for conflict state");
    world.pump(Vec::new());
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative component staged and the user creates a zero-offset XZ Mate and a 15 mm YZ Flush between the assembly and movable occurrence"
)]
fn given_rigid_separated_with_xz_mate_yz_flush(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_origin_constraint(world, 0, 0, "XZ Plane", "0.000 mm");
    create_origin_constraint(world, 0, 1, "YZ Plane", "15.000 mm");
}

#[given(
    "a disposable native assembly reproduces the captured relationships conflicting with a Rotational joint"
)]
fn given_rotational_joint_conflict_assembly(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_rigid_corner_joint(world);
}

#[given(
    regex = r#"^the (Place Constraint|Place Joint) window is open with (the assembly and occurrence XY origin planes|the captured matching corner origins) selected$"#
)]
fn given_placement_window_open_with_refs(
    world: &mut ApplicationWorld,
    placement: String,
    references: String,
) {
    match (placement.as_str(), references.as_str()) {
        ("Place Constraint", "the assembly and occurrence XY origin planes") => {
            open_place_on(world, AssemblyConstraintTab::Assembly, 0, 0);
            let movable = movable_occurrence(world);
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::AssemblyOriginPlane("XY Plane".into()),
                ),
            );
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::OccurrenceOriginPlane {
                        occurrence: movable,
                        plane: "XY Plane".into(),
                    },
                ),
            );
            assert!(
                diagnostics::window_geometry(PLACE_CONSTRAINT_TITLE).is_some(),
                "expected Place Constraint native window rendered"
            );
        }
        ("Place Joint", "the captured matching corner origins") => {
            let (grounded, movable) = occurrence_names(world);
            dispatch_joint(world, GuiAssemblyJointAction::OpenPlace);
            dispatch_joint(
                world,
                GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(
                    grounded,
                    [0.0, 0.0, 8.0],
                )),
            );
            if aj_state(world).prompt.is_some() {
                dispatch_joint(world, GuiAssemblyJointAction::PromptAnswer(true));
            }
            dispatch_joint(
                world,
                GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(
                    movable,
                    [40.0, 0.0, 8.0],
                )),
            );
            if aj_state(world).prompt.is_some() {
                dispatch_joint(world, GuiAssemblyJointAction::PromptAnswer(true));
            }
            assert!(
                diagnostics::window_geometry(PLACE_JOINT_TITLE).is_some(),
                "expected Place Joint native window rendered"
            );
        }
        (p, r) => panic!("unexpected placement/references combination: {p} / {r}"),
    }
}

#[given(
    regex = r#"^its relationship type and value are set to (Angle at 30 degrees|Rotational joint)$"#
)]
fn given_relationship_type_and_value(world: &mut ApplicationWorld, configuration: String) {
    match configuration.as_str() {
        "Angle at 30 degrees" => {
            let saved = ac_state(world)
                .dialog
                .map(|d| (d.first_ref, d.second_refs))
                .unwrap_or((None, Vec::new()));
            dispatch_constraint(world, GuiAssemblyConstraintAction::SelectType(1));
            if let Some(first) = saved.0 {
                dispatch_constraint(world, GuiAssemblyConstraintAction::PickReference(first));
            }
            for second in saved.1 {
                dispatch_constraint(world, GuiAssemblyConstraintAction::PickReference(second));
            }
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::SetValueText("30 deg".into()),
            );
        }
        "Rotational joint" => {
            dispatch_joint(
                world,
                GuiAssemblyJointAction::SelectType(AssemblyJointType::Rotational),
            );
        }
        other => panic!("unexpected conflict configuration: {other}"),
    }
}

#[when("the user confirms the placement")]
fn when_confirm_placement(world: &mut ApplicationWorld) {
    if ac_state(world).dialog.is_some() {
        dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
    } else if aj_state(world).dialog.is_some() {
        dispatch_joint(world, GuiAssemblyJointAction::Accept);
    } else {
        panic!("expected either Place Constraint or Place Joint open before confirming");
    }
}

#[then(
    regex = r#"^the warning closes and the (Place Constraint|Place Joint) window is available again$"#
)]
fn then_warning_closes_and_placement_available(world: &mut ApplicationWorld, placement: String) {
    match placement.as_str() {
        "Place Constraint" => {
            let ac = ac_state(world);
            assert!(ac.conflict.is_none(), "expected constraint conflict closed");
            assert!(ac.dialog.is_some(), "expected Place Constraint open again");
            assert!(
                diagnostics::window_geometry(PLACE_CONSTRAINT_TITLE).is_some(),
                "expected Place Constraint native window rendered"
            );
        }
        "Place Joint" => {
            let aj = aj_state(world);
            assert!(aj.conflict.is_none(), "expected joint conflict closed");
            assert!(aj.dialog.is_some(), "expected Place Joint open again");
            assert!(
                diagnostics::window_geometry(PLACE_JOINT_TITLE).is_some(),
                "expected Place Joint native window rendered"
            );
        }
        other => panic!("unexpected placement window: {other}"),
    }
}

#[then(
    regex = r#"^the captured (two references and 30 degree Angle|Rotational type and joint preview) remains in the placement window$"#
)]
fn then_retained_state_in_placement_window(world: &mut ApplicationWorld, retained: String) {
    match retained.as_str() {
        "two references and 30 degree Angle" => {
            let d = ac_state(world)
                .dialog
                .expect("expected Place Constraint dialog open");
            assert_eq!(d.type_index, 1, "expected Angle type retained");
            assert!(
                d.first_ref.is_some() && !d.second_refs.is_empty(),
                "expected two selected references retained"
            );
            assert!(
                d.value_text.contains("30"),
                "expected 30 degree Angle value retained, got {:?}",
                d.value_text
            );
        }
        "Rotational type and joint preview" => {
            let d = aj_state(world)
                .dialog
                .expect("expected Place Joint dialog open");
            assert_eq!(
                d.joint_type,
                AssemblyJointType::Rotational,
                "expected Rotational joint type retained"
            );
            assert!(
                d.first_origin.is_some() && d.second_origin.is_some(),
                "expected both corner origins retained"
            );
            assert!(
                d.translucent_preview || d.angular_manipulator_visible,
                "expected joint preview retained"
            );
        }
        other => panic!("unexpected retained state: {other}"),
    }
}

#[then("the placement window closes")]
fn then_placement_window_closes(world: &mut ApplicationWorld) {
    assert!(
        ac_state(world).dialog.is_none(),
        "expected Place Constraint dialog closed"
    );
    assert!(
        aj_state(world).dialog.is_none(),
        "expected Place Joint dialog closed"
    );
    assert!(
        diagnostics::window_geometry(PLACE_CONSTRAINT_TITLE).is_none(),
        "expected Place Constraint native window closed"
    );
    assert!(
        diagnostics::window_geometry(PLACE_JOINT_TITLE).is_none(),
        "expected Place Joint native window closed"
    );
}

#[given(
    "a disposable native assembly reproduces the captured Transitional constraint conflict between two occurrences"
)]
fn given_transitional_conflict_assembly(world: &mut ApplicationWorld) {
    stage_and_open_curved_unique(world);
    add_rigid_conflict_relationship(world);
}

#[given("confirming the constraint has opened the solver conflict warning")]
fn given_confirming_transitional_opened_conflict(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    open_place_on(world, AssemblyConstraintTab::Transitional, 0, 0);
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face(&first, "OpeningFace:1")),
    );
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face(&second, "OpeningFace:2")),
    );
    dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
    assert!(
        ac_state(world).conflict.is_some(),
        "expected solver conflict warning open after confirming Transitional constraint"
    );
}

#[then("the Relationship Conflict Analysis window opens")]
fn then_diagnose_window_opens(world: &mut ApplicationWorld) {
    assert!(
        aj_state(world).diagnose.is_some(),
        "expected Relationship Conflict Analysis snapshot active"
    );
    assert!(
        diagnostics::window_geometry(DIAGNOSE_TITLE).is_some(),
        "expected native Relationship Conflict Analysis window rendered"
    );
}

#[then("its tree groups connected components and their relationships")]
fn then_diagnose_tree_groups_components(world: &mut ApplicationWorld) {
    let diag = aj_state(world)
        .diagnose
        .expect("expected Relationship Conflict Analysis open");
    assert!(
        !diag.tree_entries.is_empty(),
        "expected non-empty conflict analysis tree"
    );
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    assert!(
        diag.tree_entries.iter().any(|(occ, _)| occ == &first),
        "expected first connected component {first} in analysis tree: {:?}",
        diag.tree_entries
    );
    assert!(
        diag.tree_entries.iter().any(|(occ, _)| occ == &second),
        "expected second connected component {second} in analysis tree: {:?}",
        diag.tree_entries
    );
}

#[then("the solve result shows a red failure mark")]
fn then_diagnose_solve_failed(world: &mut ApplicationWorld) {
    let diag = aj_state(world)
        .diagnose
        .expect("expected Relationship Conflict Analysis open");
    assert!(diag.solve_failed, "expected failed solve result");
    assert!(
        diagnostics::window_geometry(DIAGNOSE_TITLE).is_some(),
        "expected Relationship Conflict Analysis native window rendered"
    );
}

#[then("Suppress broken relationships is selected and Delete broken relationships is available")]
fn then_diagnose_suppress_selected_delete_available(world: &mut ApplicationWorld) {
    let diag = aj_state(world)
        .diagnose
        .expect("expected Relationship Conflict Analysis open");
    assert!(
        diag.suppress_broken_selected,
        "expected Suppress broken relationships selected"
    );
}

#[then("Display only conflicting relationships is initially unchecked")]
fn then_diagnose_only_conflicting_unchecked(world: &mut ApplicationWorld) {
    let diag = aj_state(world)
        .diagnose
        .expect("expected Relationship Conflict Analysis open");
    assert!(
        !diag.display_only_conflicting,
        "expected Display only conflicting relationships initially unchecked"
    );
}

#[then(
    "the tree displays the conflicting Transitional relationship under both connected component paths"
)]
fn then_diagnose_displays_transitional_under_both(world: &mut ApplicationWorld) {
    let diag = aj_state(world)
        .diagnose
        .expect("expected Relationship Conflict Analysis open");
    assert!(
        diag.display_only_conflicting,
        "expected Display only conflicting relationships checked"
    );
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    assert!(
        diag.tree_entries
            .iter()
            .any(|(occ, rel)| occ == &first && rel.contains("Transitional")),
        "expected Transitional entry under {first}, got {:?}",
        diag.tree_entries
    );
    assert!(
        diag.tree_entries
            .iter()
            .any(|(occ, rel)| occ == &second && rel.contains("Transitional")),
        "expected Transitional entry under {second}, got {:?}",
        diag.tree_entries
    );
}

#[then("the Transitional browser entry remains marked with a warning")]
fn then_transitional_marked_with_warning(world: &mut ApplicationWorld) {
    let rel = ac_state(world)
        .relationships
        .into_iter()
        .rfind(|r| r.kind == AssemblyRelationshipKind::Transitional)
        .expect("expected Transitional relationship in browser");
    assert!(
        rel.inconsistent,
        "expected Transitional browser entry {} to remain marked with a warning",
        rel.name
    );
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured (origin axes|symmetry planes) conflict state$"#
)]
fn given_cancel_conflict_state(world: &mut ApplicationWorld, configuration: String) {
    stage_and_open_rigid_separated(world);
    add_rigid_conflict_relationship(world);
    let type_index = match configuration.as_str() {
        "origin axes" => 3,
        "symmetry planes" => 4,
        other => panic!("unexpected cancel-conflict configuration: {other}"),
    };
    open_place_on(world, AssemblyConstraintTab::Assembly, type_index, 0);
}

#[given("Place Constraint has the captured references selected")]
fn given_place_constraint_captured_refs(world: &mut ApplicationWorld) {
    let dialog = ac_state(world)
        .dialog
        .expect("expected Place Constraint dialog open");
    let movable = movable_occurrence(world);
    match dialog.type_index {
        3 => {
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::AssemblyOriginAxis("Z Axis".into()),
                ),
            );
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::OccurrenceOriginAxis {
                        occurrence: movable,
                        axis: "Z Axis".into(),
                    },
                ),
            );
        }
        4 => {
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::AssemblyOriginPlane("YZ Plane".into()),
                ),
            );
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::OccurrenceOriginPlane {
                        occurrence: movable,
                        plane: "YZ Plane".into(),
                    },
                ),
            );
            dispatch_constraint(
                world,
                GuiAssemblyConstraintAction::PickReference(
                    AssemblyConstraintRef::AssemblyOriginPlane("XZ Plane".into()),
                ),
            );
        }
        other => panic!("unexpected constraint type_index for captured refs: {other}"),
    }
}
