// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-relationship-edit`.

use super::assembly_constraint_dialog::{ac_state, dispatch_constraint, movable_occurrence};
use super::assembly_joint_dialog::{aj_state, dispatch_joint, last_joint};
use super::*;
use cucumber::{then, when};
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintMode, GuiAssemblyJointAction, GuiJointMode,
    GuiRelationshipEntry,
};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::AssemblyConstraintRef;

const EDIT_CONSTRAINT_TITLE: &str = "Edit Constraint";
const EDIT_JOINT_TITLE: &str = "Edit Joint";

pub(super) fn is_common_relationship_edit_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with("features/assembly/common-relationship-edit/common-relationship-edit.feature")
    })
}

pub(super) fn handle_cancel_edit(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_edit_feature(world) {
        return false;
    }
    if aj_state(world).dialog.is_some() {
        dispatch_joint(world, GuiAssemblyJointAction::Close);
        return true;
    }
    if ac_state(world).dialog.is_some() {
        dispatch_constraint(world, GuiAssemblyConstraintAction::Close);
        return true;
    }
    false
}

fn active_angle_constraint(world: &mut ApplicationWorld) -> GuiRelationshipEntry {
    ac_state(world)
        .relationships
        .into_iter()
        .rfind(|r| r.kind == AssemblyRelationshipKind::Angle)
        .expect("expected active Angle constraint")
}

fn straight_edge(occ: &str, id: &str, start: [f64; 3], end: [f64; 3]) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceStraightEdge {
        occurrence: occ.to_owned(),
        edge_id: id.to_owned(),
        start,
        end,
    }
}

fn parse_signed_mm(raw: &str) -> f64 {
    raw.trim()
        .replace("minus ", "-")
        .replace("mm", "")
        .trim()
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("expected numeric mm value in {raw:?}"))
}

fn committed_occurrence_transform(world: &mut ApplicationWorld, occ_name: &str) -> [f64; 16] {
    let doc = world.state().document.expect("expected active assembly");
    world
        .app()
        .owner
        .assembly_occurrence_transform(doc, occ_name)
        .unwrap_or_else(|| panic!("expected committed transform for occurrence {occ_name}"))
}

fn transforms_differ(a: &[f64; 16], b: &[f64; 16]) -> bool {
    a.iter()
        .zip(b.iter())
        .any(|(lhs, rhs)| (lhs - rhs).abs() > 1e-4)
}

#[when("the user opens Edit Joint and changes the gap to 10 mm")]
fn when_open_edit_joint_and_change_gap_10(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch_joint(world, GuiAssemblyJointAction::OpenEdit(id));
    assert!(
        diagnostics::window_geometry(EDIT_JOINT_TITLE).is_some(),
        "expected Edit Joint native window to be rendered"
    );
    dispatch_joint(world, GuiAssemblyJointAction::SetGapText("10 mm".into()));
}

pub(super) fn handle_joint_preview_catchall(world: &mut ApplicationWorld, step: &str) -> bool {
    if !is_common_relationship_edit_feature(world) {
        return false;
    }
    match step {
        "a translucent component preview appears in a changed position" => {
            assert_translucent_joint_preview_changed_position(world);
            true
        }
        "the preview disappears and the component returns to its previous visible position" => {
            assert_preview_disappears_and_returns(world);
            true
        }
        _ => false,
    }
}

fn assert_translucent_joint_preview_changed_position(world: &mut ApplicationWorld) {
    let dialog = aj_state(world)
        .dialog
        .expect("expected Edit Joint dialog open");
    assert!(matches!(dialog.mode, GuiJointMode::Edit(_)));
    assert!(
        dialog.translucent_preview,
        "expected translucent component preview during Edit Joint"
    );
    assert!(
        (parse_signed_mm(&dialog.gap_text) - 10.0).abs() < 1e-2,
        "expected Edit Joint gap text to be 10 mm, got {:?}",
        dialog.gap_text
    );
    let movable = movable_occurrence(world);
    let committed = committed_occurrence_transform(world, &movable);
    let preview = world
        .app()
        .owner
        .assembly_joint_preview_transform(&movable)
        .expect("expected live preview transform for movable occurrence");
    assert!(
        transforms_differ(&committed, &preview),
        "expected joint preview transform to differ from committed transform"
    );
}

fn assert_preview_disappears_and_returns(world: &mut ApplicationWorld) {
    assert!(
        aj_state(world).dialog.is_none(),
        "expected Edit Joint dialog closed after cancel"
    );
    assert!(
        diagnostics::window_geometry(EDIT_JOINT_TITLE).is_none(),
        "expected Edit Joint native window closed after cancel"
    );
    let movable = movable_occurrence(world);
    assert!(
        world
            .app()
            .owner
            .assembly_joint_preview_transform(&movable)
            .is_none(),
        "expected joint preview transforms cleared after cancel"
    );
    let joint = last_joint(world);
    assert!(
        (joint.offset + 5.0).abs() < 1e-2,
        "expected committed Rigid joint gap to remain -5 mm, got {}",
        joint.offset
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected visible shaded components in the viewport after cancel"
    );
}

#[then("the gap still displays minus 5 mm")]
fn then_gap_still_displays_minus_5_mm(world: &mut ApplicationWorld) {
    let dialog = aj_state(world)
        .dialog
        .expect("expected Edit Joint dialog open");
    assert!(
        (parse_signed_mm(&dialog.gap_text) + 5.0).abs() < 1e-2,
        "expected Edit Joint gap to still display -5 mm, got {:?}",
        dialog.gap_text
    );
}

pub(super) fn handle_given_enable_angle_limits_10_deg(world: &mut ApplicationWorld) -> bool {
    if !is_common_relationship_edit_feature(world) {
        return false;
    }
    let id = active_angle_constraint(world).id;
    dispatch_constraint(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch_constraint(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch_constraint(world, GuiAssemblyConstraintAction::SetMaxEnabled(true));
    dispatch_constraint(world, GuiAssemblyConstraintAction::SetMinEnabled(true));
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 deg".into()),
    );
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::SetMinText("10 deg".into()),
    );
    dispatch_constraint(world, GuiAssemblyConstraintAction::Accept);
    true
}

#[when(
    "the user opens Edit Constraint and selects the movable occurrence's different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm as the reference vector"
)]
fn when_open_edit_constraint_and_select_y_edge(world: &mut ApplicationWorld) {
    let id = active_angle_constraint(world).id;
    let movable = movable_occurrence(world);
    dispatch_constraint(world, GuiAssemblyConstraintAction::OpenEdit(id));
    assert!(
        diagnostics::window_geometry(EDIT_CONSTRAINT_TITLE).is_some(),
        "expected Edit Constraint native window to be rendered"
    );
    dispatch_constraint(world, GuiAssemblyConstraintAction::SetActiveSelector(2));
    dispatch_constraint(
        world,
        GuiAssemblyConstraintAction::PickReference(straight_edge(
            &movable,
            "EdgeY",
            [0.0, 0.0, 0.0],
            [0.0, 30.0, 0.0],
        )),
    );
}

#[then("the original edge is highlighted and the occurrence is back in its previous pose")]
fn then_original_edge_highlighted_and_previous_pose(world: &mut ApplicationWorld) {
    let movable = movable_occurrence(world);
    let expected_edge = straight_edge(&movable, "EdgeX", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let ac = ac_state(world);
    let dialog = ac
        .dialog
        .as_ref()
        .expect("expected Edit Constraint dialog open");
    assert!(matches!(dialog.mode, GuiAssemblyConstraintMode::Edit(_)));
    assert_eq!(dialog.solution, 2, "expected third Angle solution");
    assert_eq!(
        dialog.third_ref.as_ref(),
        Some(&expected_edge),
        "expected original local X-directed edge restored as third reference"
    );
    assert!(
        ac.highlighted_refs.contains(&expected_edge),
        "expected original local X-directed edge to be highlighted"
    );
    let preview = ac
        .preview_transforms
        .get(&movable)
        .unwrap_or_else(|| panic!("expected preview transform for {movable} when reopened"));
    let committed = committed_occurrence_transform(world, &movable);
    assert!(
        !transforms_differ(&committed, preview),
        "expected reopened constraint preview to match committed previous pose"
    );
}
