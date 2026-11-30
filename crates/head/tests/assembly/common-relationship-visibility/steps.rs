// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-relationship-visibility`.

use super::assembly_constraint_dialog::{
    ac_state, circular_edge, curved_face, dispatch_constraint, first_occurrence,
    movable_occurrence, open_place_on, planar_face, stage_and_open_curved_unique,
    stage_and_open_insert_openings, stage_and_open_rigid_separated,
};
use super::assembly_joint_dialog::{aj_state, dispatch_joint};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyJointAction, GuiConflictChoice, GuiRelationshipEntry,
};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};

pub(super) fn is_common_relationship_visibility_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with(
            "features/assembly/common-relationship-visibility/common-relationship-visibility.feature",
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
                AssemblyRelationshipKind::Ball
                    | AssemblyRelationshipKind::Insert
                    | AssemblyRelationshipKind::Tangent
                    | AssemblyRelationshipKind::Symmetry
                    | AssemblyRelationshipKind::Angle
            )
        })
        .expect("expected active Ball, Insert, Tangent, Symmetry, or Angle relationship")
}

fn toggle_active_visibility(world: &mut ApplicationWorld) {
    let rel = active_relationship(world);
    if rel.kind.is_joint() {
        dispatch_joint(world, GuiAssemblyJointAction::ToggleVisibility(rel.id));
    } else {
        dispatch_constraint(world, GuiAssemblyConstraintAction::ToggleVisibility(rel.id));
    }
}

fn assert_glyph_visible(world: &mut ApplicationWorld, expected: bool) {
    let rel = active_relationship(world);
    assert_eq!(
        rel.visible, expected,
        "expected relationship {} visibility to be {expected}",
        rel.name
    );
    let ac = ac_state(world);
    assert_eq!(
        ac.visible_glyphs.contains(&rel.id),
        expected,
        "expected constraint visible_glyphs membership for {} to be {expected}",
        rel.name
    );
    if rel.kind.is_joint() {
        let aj = aj_state(world);
        assert_eq!(
            aj.visible_glyphs.contains(&rel.id),
            expected,
            "expected joint visible_glyphs membership for {} to be {expected}",
            rel.name
        );
    }
}

pub(super) fn handle_visibility_checked(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_visibility_feature(world) {
        return false;
    }
    assert_glyph_visible(world, true);
    true
}

pub(super) fn handle_choose_visibility_again(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_visibility_feature(world) {
        return false;
    }
    toggle_active_visibility(world);
    true
}

#[given(
    regex = r#"^a disposable copy of `([^`]+)` is open with (`[^`]+`(?: and `[^`]+`)?) staged at their relative paths$"#
)]
fn given_disposable_fixture_with_components(
    world: &mut ApplicationWorld,
    fixture: String,
    _components: String,
) {
    match fixture.as_str() {
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad" => {
            stage_and_open_rigid_separated(world);
        }
        "fixtures/cad/assembly-insert-through-hole-candidate/insert-openings-relative.oad" => {
            stage_and_open_insert_openings(world);
        }
        "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad" => {
            stage_and_open_curved_unique(world);
        }
        other => panic!("unexpected fixture path for common-relationship-visibility: {other}"),
    }
}

#[given("the user creates an Insert between the opening edges of Bore:1 and Bore:2")]
fn given_create_insert_openings(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 3, 0);
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge("Bore:1", "Opening:1")),
    );
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge("Bore:2", "Opening:2")),
    );
    dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user creates a second-solution Tangent between the Component:2 curved face and a Component:1 planar face"
)]
fn given_create_second_solution_tangent(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 2, 1);
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face("Component:2", "Cylinder:1")),
    );
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face("Component:1", "Face:1", 0.0, 1.0)),
    );
    dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
    if ac_state(world).conflict.is_some() {
        dispatch_constraint(
            world,
            GuiAssemblyConstraintAction::ConflictChoice(GuiConflictChoice::Accept),
        );
    }
}

#[given(
    "the user creates an assembly plane 45 mm from YZ toward the second occurrence and a Symmetry between the facing planar sides about that plane"
)]
fn given_create_plane_and_symmetry(world: &mut ApplicationWorld) {
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::AddWorkPlane {
            base_plane: "YZ Plane".into(),
            offset_mm: 45.0,
        },
    );
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    open_place_on(world, AssemblyConstraintTab::Assembly, 4, 0);
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 40.0, 1.0)),
    );
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:2", 60.0, -1.0)),
    );
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyWorkPlane {
            name: "Work Plane1".into(),
            offset_mm: 45.0,
        }),
    );
    dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    regex = r#"^the resulting (Ball joint|Insert constraint|Tangent constraint|Symmetry constraint|Angle constraint) has its relationship glyph hidden$"#
)]
fn given_resulting_relationship_glyph_hidden(world: &mut ApplicationWorld, relationship: String) {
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
    assert_glyph_visible(world, false);
}

#[when("the user chooses Visibility from its browser context menu")]
fn when_choose_visibility_from_browser_context_menu(world: &mut ApplicationWorld) {
    toggle_active_visibility(world);
}

#[then("a visibility indicator appears beside the browser entry")]
fn then_visibility_indicator_appears(world: &mut ApplicationWorld) {
    assert_glyph_visible(world, true);
}

#[when("the user reopens the relationship context menu")]
fn when_reopen_relationship_context_menu(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let _ = active_relationship(world);
}

#[then("the relationship remains listed in the browser")]
fn then_relationship_remains_listed(world: &mut ApplicationWorld) {
    let rel = active_relationship(world);
    assert_glyph_visible(world, false);
    let ac = ac_state(world);
    assert!(
        ac.relationships.iter().any(|r| r.id == rel.id),
        "expected relationship {} to remain listed in the browser",
        rel.name
    );
}
