// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-relationship-other-half`.

use super::assembly_constraint_dialog::{ac_state, dispatch_constraint};
use super::assembly_joint_dialog::dispatch_joint;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAssemblyConstraintAction, GuiAssemblyJointAction, GuiRelationshipEntry};
use oblikovati_model::assembly::AssemblyRelationshipKind;

fn active_relationship(world: &mut ApplicationWorld) -> GuiRelationshipEntry {
    ac_state(world)
        .relationships
        .into_iter()
        .rfind(|r| {
            matches!(
                r.kind,
                AssemblyRelationshipKind::Ball
                    | AssemblyRelationshipKind::Insert
                    | AssemblyRelationshipKind::Tangent
                    | AssemblyRelationshipKind::Symmetry
                    | AssemblyRelationshipKind::Angle
            )
        })
        .expect("expected active Ball, Insert, Tangent, Symmetry, or Angle relationship")
}

#[given(
    regex = r#"^the resulting (Ball joint|Insert constraint|Tangent constraint|Symmetry constraint|Angle constraint) connects two component occurrences$"#
)]
fn given_resulting_relationship_connects_two_occurrences(
    world: &mut ApplicationWorld,
    relationship: String,
) {
    let expected_kind = match relationship.as_str() {
        "Ball joint" => AssemblyRelationshipKind::Ball,
        "Insert constraint" => AssemblyRelationshipKind::Insert,
        "Tangent constraint" => AssemblyRelationshipKind::Tangent,
        "Symmetry constraint" => AssemblyRelationshipKind::Symmetry,
        "Angle constraint" => AssemblyRelationshipKind::Angle,
        other => panic!("unexpected relationship: {other}"),
    };
    let rel = active_relationship(world);
    assert_eq!(
        rel.kind, expected_kind,
        "expected {relationship} in browser, got {:?}",
        rel.kind
    );
    assert_eq!(
        rel.occurrences.len(),
        2,
        "expected {} to connect two component occurrences, got {:?}",
        rel.name,
        rel.occurrences
    );
    assert_ne!(
        rel.occurrences[0], rel.occurrences[1],
        "expected {} to connect two distinct occurrences",
        rel.name
    );
    let browser = world
        .state()
        .browser
        .clone()
        .expect("expected assembly model browser snapshot");
    for occ in &rel.occurrences {
        assert!(
            browser.occurrences.iter().any(|row| row.name == *occ),
            "expected occurrence {occ} listed in assembly browser"
        );
    }
}

#[when("the user chooses Other Half from its browser context menu")]
fn when_choose_other_half_from_browser_context_menu(world: &mut ApplicationWorld) {
    let rel = active_relationship(world);
    let from_occurrence = rel.occurrences.first().cloned();
    if rel.kind.is_joint() {
        dispatch_joint(
            world,
            GuiAssemblyJointAction::OtherHalf {
                id: rel.id,
                from_occurrence,
            },
        );
    } else {
        dispatch_constraint(
            world,
            GuiAssemblyConstraintAction::OtherHalf {
                id: rel.id,
                from_occurrence,
            },
        );
    }
}

#[then("the browser reveals connected occurrence branches with entries for the relationship")]
fn then_browser_reveals_connected_occurrence_branches(world: &mut ApplicationWorld) {
    let rel = active_relationship(world);
    let ac = ac_state(world);
    let browser = world
        .state()
        .browser
        .clone()
        .expect("expected assembly model browser snapshot");
    assert_eq!(
        rel.occurrences.len(),
        2,
        "expected {} to connect two occurrences, got {:?}",
        rel.name,
        rel.occurrences
    );
    for occ in &rel.occurrences {
        assert!(
            ac.expanded_occurrences.contains(occ),
            "expected connected occurrence branch {occ} to be expanded; expanded = {:?}",
            ac.expanded_occurrences
        );
        let row = browser
            .occurrences
            .iter()
            .find(|row| row.name == *occ)
            .unwrap_or_else(|| panic!("expected occurrence {occ} in assembly browser"));
        assert!(
            row.relationships
                .iter()
                .any(|entry| entry.contains(&rel.name)),
            "expected occurrence {occ} to contain an entry for {}, got {:?}",
            rel.name,
            row.relationships
        );
    }
}

#[then("a relationship entry under a connected occurrence is selected")]
fn then_relationship_entry_under_connected_occurrence_selected(world: &mut ApplicationWorld) {
    let rel = active_relationship(world);
    let ac = ac_state(world);
    let (selected_id, selected_occ) = ac
        .selected_relationship
        .expect("expected a relationship entry to be selected after Other Half");
    assert_eq!(
        selected_id, rel.id,
        "expected selected relationship id {} to match {}",
        selected_id, rel.id
    );
    let occ = selected_occ
        .expect("expected selected relationship entry to be under a connected occurrence");
    assert!(
        rel.occurrences.contains(&occ),
        "expected selected occurrence {occ} to be one of {:?}",
        rel.occurrences
    );
    assert!(
        ac.expanded_occurrences.contains(&occ),
        "expected selected occurrence branch {occ} to remain expanded"
    );
}
