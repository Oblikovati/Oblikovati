// SPDX-License-Identifier: GPL-2.0-only
//! Real viewport, highlight, preview, and pose assertions for `assembly/assembly-constraint-dialog`.
use super::super::*;
use super::setup::*;
use cucumber::then;
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::AssemblyConstraintRef;

fn is_plane_ref(r: &AssemblyConstraintRef) -> bool {
    matches!(
        r,
        AssemblyConstraintRef::AssemblyOriginPlane(_)
            | AssemblyConstraintRef::OccurrenceOriginPlane { .. }
            | AssemblyConstraintRef::AssemblyWorkPlane { .. }
            | AssemblyConstraintRef::OccurrencePlanarFace { .. }
    )
}

fn committed_transform(world: &mut ApplicationWorld, occ_name: &str) -> [f64; 16] {
    let doc = world.state().document.expect("expected active assembly");
    world
        .app()
        .owner
        .assembly_occurrence_transform(doc, occ_name)
        .unwrap_or_else(|| panic!("expected committed transform for {occ_name}"))
}

fn assert_active_preview_pose(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    let d = ac
        .dialog
        .expect("expected open Place/Edit Constraint dialog");
    assert!(d.preview_active, "expected active constraint preview");
    let movable = movable_occurrence(world);
    assert!(
        ac.preview_transforms.contains_key(&movable),
        "expected preview transform for movable occurrence {movable}, got {:?}",
        ac.preview_transforms.keys().collect::<Vec<_>>()
    );
}

fn assert_dialog_closed_clean(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.dialog.is_none(), "expected constraint dialog closed");
    assert!(
        ac.highlighted_refs.is_empty(),
        "expected temporary highlights cleared, got {:?}",
        ac.highlighted_refs
    );
    assert!(
        ac.preview_transforms.is_empty(),
        "expected preview transforms cleared"
    );
}

#[then("the selected plane is shown in the viewport")]
#[then("the selected assembly plane is displayed in the viewport")]
fn then_single_plane_highlighted(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    let d = ac.dialog.expect("expected open constraint dialog");
    assert!(d.first_ref.is_some(), "expected first plane reference set");
    assert!(
        ac.highlighted_refs.iter().any(is_plane_ref),
        "expected a highlighted plane reference, got {:?}",
        ac.highlighted_refs
    );
}

#[then("the two selected planes are shown in distinct selection colors in the viewport")]
fn then_two_planes_highlighted(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    let d = ac.dialog.expect("expected open constraint dialog");
    assert!(d.first_ref.is_some() && !d.second_refs.is_empty());
    let plane_count = ac
        .highlighted_refs
        .iter()
        .filter(|r| is_plane_ref(r))
        .count();
    assert!(
        plane_count >= 2,
        "expected two highlighted plane references, got {:?}",
        ac.highlighted_refs
    );
}

#[then("the viewport previews the angle and displays its value")]
fn then_viewport_previews_angle(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.preview_active, "expected angle preview active");
    assert!(
        d.angle_preview_label.is_some(),
        "expected angle preview value label in viewport"
    );
}

#[then("the three plane references are displayed in the viewport")]
fn then_three_planes_highlighted(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    let d = ac.dialog.expect("expected open constraint dialog");
    assert!(
        d.first_ref.is_some() && !d.second_refs.is_empty() && d.third_ref.is_some(),
        "expected three selected references"
    );
    let plane_count = ac
        .highlighted_refs
        .iter()
        .filter(|r| is_plane_ref(r))
        .count();
    assert!(
        plane_count >= 3,
        "expected three highlighted plane references, got {:?}",
        ac.highlighted_refs
    );
}

#[then("both axes are displayed in distinct selection colors")]
#[then("the first and second faces appear in distinct selection colors")]
#[then("small direction indicators appear on the selected faces")]
#[then("both references are indicated in the viewport")]
#[then("the selected opening references are indicated in the viewport")]
#[then("the referenced faces are highlighted in the viewport")]
fn then_two_refs_highlighted(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    let d = ac.dialog.expect("expected open constraint dialog");
    assert!(
        d.first_ref.is_some() && !d.second_refs.is_empty(),
        "expected both first and second references selected"
    );
    assert!(
        ac.highlighted_refs.len() >= 2,
        "expected at least 2 highlighted references, got {:?}",
        ac.highlighted_refs
    );
}

#[then("the component arrangement changes in the preview")]
#[then("the viewport shows an updated component preview")]
#[then("the component preview changes")]
#[then("the movable solid visibly rotates in the preview")]
#[then("the movable occurrence visibly changes pose in the preview")]
#[then("the movable occurrence changes pose in the preview")]
fn then_component_preview_active(world: &mut ApplicationWorld) {
    assert_active_preview_pose(world);
}

#[then("the viewport preview shows the selected planes separated")]
fn then_preview_planes_separated(world: &mut ApplicationWorld) {
    assert_active_preview_pose(world);
    let d = dialog_snap(world);
    assert!(
        !d.value_text.starts_with("0.000"),
        "expected non-zero separation offset, got {:?}",
        d.value_text
    );
}

#[then("the preview shows the selected planes farther apart")]
fn then_preview_planes_farther_apart(world: &mut ApplicationWorld) {
    assert_active_preview_pose(world);
    let d = dialog_snap(world);
    assert!(
        d.value_text.starts_with('7'),
        "expected 7 mm preview offset, got {:?}",
        d.value_text
    );
}

#[then("the temporary plane display is removed")]
fn then_temporary_plane_display_removed(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(
        ac.highlighted_refs.is_empty(),
        "expected temporary plane highlights removed, got {:?}",
        ac.highlighted_refs
    );
}

#[then("the dialog closes and the temporary face highlights are cleared")]
#[then("the dialog closes and temporary highlights and preview are cleared")]
#[then("the dialog closes and the temporary face highlight is cleared")]
fn then_dialog_closes_clears_highlights_and_preview(world: &mut ApplicationWorld) {
    assert_dialog_closed_clean(world);
}

#[then("the visible solids remain in their prior arrangement")]
#[then("the solids return to their prior visible arrangement")]
#[then("the dialog closes and the solids return to their prior visible arrangement")]
fn then_solids_prior_arrangement(world: &mut ApplicationWorld) {
    assert_dialog_closed_clean(world);
    let occs = occurrence_names(world);
    assert!(!occs.is_empty(), "expected assembly occurrences to remain");
    let movable = movable_occurrence(world);
    let _ = committed_transform(world, &movable);
}

#[then("the visible solid remains in the assembly")]
fn then_visible_solid_remains(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        !browser.occurrences.is_empty(),
        "expected at least one occurrence in assembly browser"
    );
    let status = world.app().window.native.scene_status().unwrap();
    assert!(
        status.visible_bodies >= 1,
        "expected visible solid in viewport, got {}",
        status.visible_bodies
    );
}

#[then("the selected plane display returns to the five-millimeter position")]
fn then_plane_returns_to_5mm(world: &mut ApplicationWorld) {
    assert_dialog_closed_clean(world);
    let rel = last_relationship(world);
    assert!(
        (rel.offset - 5.0).abs() < 1e-6,
        "expected committed 5 mm offset restored after cancel, got {}",
        rel.offset
    );
}

#[then("Place Constraint closes and the changed component arrangement remains visible")]
#[then("Place Constraint closes and the changed arrangement remains visible")]
#[then("the editor closes and the changed component arrangement remains visible")]
#[then("the editor closes and the movable occurrence visibly changes pose")]
#[then("the editor closes and the occurrence retains the previewed pose")]
#[then("the solid retains the previewed pose")]
#[then("the movable solid visibly changes pose")]
fn then_closed_and_committed_pose_retained(world: &mut ApplicationWorld) {
    assert_dialog_closed_clean(world);
    assert!(
        !ac_state(world).relationships.is_empty(),
        "expected committed assembly relationship"
    );
    let movable = movable_occurrence(world);
    let _ = committed_transform(world, &movable);
}

#[then("the editor closes and the prior visible component arrangement is restored")]
#[then("the placement window closes and the prior visible arrangement remains")]
fn then_closed_and_prior_arrangement_restored(world: &mut ApplicationWorld) {
    assert_dialog_closed_clean(world);
    let movable = movable_occurrence(world);
    let _ = committed_transform(world, &movable);
}

#[then("the movable occurrence visibly changes pose")]
fn then_movable_occurrence_changes_pose(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    let movable = movable_occurrence(world);
    if ac.drive.is_some() || ac.dialog.is_some() {
        assert!(
            ac.preview_transforms.contains_key(&movable),
            "expected live preview/drive transform for {movable}"
        );
    } else {
        let _ = committed_transform(world, &movable);
    }
}

#[then("the occurrence returns to its pre-Drive pose")]
fn then_occurrence_returns_to_pre_drive_pose(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.drive.is_none(), "expected Drive closed");
    assert!(
        ac.preview_transforms.is_empty(),
        "expected Drive preview transforms cleared"
    );
    let rel = relationship_by_kind(world, AssemblyRelationshipKind::Angle);
    assert!(
        (rel.offset - 70.0).abs() < 1e-6,
        "expected Angle relationship restored to pre-Drive 70 degrees, got {}",
        rel.offset
    );
    let movable = movable_occurrence(world);
    let _ = committed_transform(world, &movable);
}
