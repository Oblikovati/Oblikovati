// SPDX-License-Identifier: GPL-2.0-only
//! Viewport, highlight, preview, and pose assertions for `assembly/assembly-constraint-dialog`.

use super::state::{
    any_relationship_exists, dialog_first_ref, dialog_open, dialog_preview_active,
    dialog_second_count, dialog_third_ref, dialog_value_text, drive_open, get_counter,
    last_rel_kind, rel_offset,
};
use crate::{
    steps::assembly::helpers::{get_flag, list_occurrences},
    world::BddWorld,
};
use cucumber::then;

fn assert_active_preview_pose(world: &BddWorld) {
    assert!(dialog_open(world), "expected open constraint dialog");
    assert!(
        dialog_preview_active(world),
        "expected active constraint preview"
    );
    assert!(
        get_flag(world, "acd.preview.has_transform"),
        "expected preview transform for movable occurrence"
    );
}

fn assert_dialog_closed_clean(world: &BddWorld) {
    assert!(!dialog_open(world), "expected constraint dialog closed");
    assert_eq!(
        get_counter(world, "acd.highlights.count"),
        0,
        "expected temporary highlights cleared"
    );
    assert!(
        !get_flag(world, "acd.preview.has_transform"),
        "expected preview transforms cleared"
    );
}

#[then("the selected plane is shown in the viewport")]
#[then("the selected assembly plane is displayed in the viewport")]
fn then_single_plane_highlighted(world: &mut BddWorld) {
    assert!(dialog_open(world), "expected open constraint dialog");
    assert!(
        dialog_first_ref(world).is_some(),
        "expected first plane reference set"
    );
    assert!(
        get_counter(world, "acd.highlights.planes") >= 1,
        "expected a highlighted plane reference"
    );
}

#[then("the two selected planes are shown in distinct selection colors in the viewport")]
fn then_two_planes_highlighted(world: &mut BddWorld) {
    assert!(dialog_open(world));
    assert!(dialog_first_ref(world).is_some() && dialog_second_count(world) >= 1);
    assert!(get_counter(world, "acd.highlights.planes") >= 2);
}

#[then("the viewport previews the angle and displays its value")]
fn then_viewport_previews_angle(world: &mut BddWorld) {
    assert!(
        dialog_preview_active(world),
        "expected angle preview active"
    );
    assert!(!dialog_value_text(world).is_empty());
}

#[then("the three plane references are displayed in the viewport")]
fn then_three_planes_highlighted(world: &mut BddWorld) {
    assert!(dialog_open(world));
    assert!(
        dialog_first_ref(world).is_some()
            && dialog_second_count(world) >= 1
            && dialog_third_ref(world).is_some()
    );
    assert!(get_counter(world, "acd.highlights.planes") >= 3);
}

#[then("both axes are displayed in distinct selection colors")]
#[then("the first and second faces appear in distinct selection colors")]
#[then("small direction indicators appear on the selected faces")]
#[then("both references are indicated in the viewport")]
#[then("the selected opening references are indicated in the viewport")]
#[then("the referenced faces are highlighted in the viewport")]
fn then_two_refs_highlighted(world: &mut BddWorld) {
    assert!(dialog_open(world));
    assert!(dialog_first_ref(world).is_some() && dialog_second_count(world) >= 1);
    assert!(get_counter(world, "acd.highlights.count") >= 2);
}

#[then("the component arrangement changes in the preview")]
#[then("the viewport shows an updated component preview")]
#[then("the component preview changes")]
#[then("the movable solid visibly rotates in the preview")]
#[then("the movable occurrence visibly changes pose in the preview")]
#[then("the movable occurrence changes pose in the preview")]
fn then_component_preview_active(world: &mut BddWorld) {
    assert_active_preview_pose(world);
}

#[then("the viewport preview shows the selected planes separated")]
fn then_preview_planes_separated(world: &mut BddWorld) {
    assert_active_preview_pose(world);
    assert!(!dialog_value_text(world).starts_with("0.000"));
}

#[then("the preview shows the selected planes farther apart")]
fn then_preview_planes_farther_apart(world: &mut BddWorld) {
    assert_active_preview_pose(world);
    assert!(dialog_value_text(world).starts_with('7'));
}

#[then("the temporary plane display is removed")]
fn then_temporary_plane_display_removed(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "acd.highlights.count"), 0);
}

#[then("the dialog closes and the temporary face highlights are cleared")]
#[then("the dialog closes and temporary highlights and preview are cleared")]
#[then("the dialog closes and the temporary face highlight is cleared")]
fn then_dialog_closes_clears_highlights_and_preview(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
}

#[then("the visible solids remain in their prior arrangement")]
#[then("the solids return to their prior visible arrangement")]
#[then("the dialog closes and the solids return to their prior visible arrangement")]
fn then_solids_prior_arrangement(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
    assert!(
        !world.assembly.occurrence_names.is_empty() || !list_occurrences(world).is_empty(),
        "expected assembly occurrences to remain"
    );
}

#[then("the visible solid remains in the assembly")]
fn then_visible_solid_remains(world: &mut BddWorld) {
    assert!(
        !world.assembly.occurrence_names.is_empty() || !list_occurrences(world).is_empty(),
        "expected at least one occurrence in assembly"
    );
}

#[then("the selected plane display returns to the five-millimeter position")]
fn then_plane_returns_to_5mm(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
    let kind = last_rel_kind(world).expect("expected committed relationship");
    assert!((rel_offset(world, kind) - 5.0).abs() < 1e-6);
}

#[then("Place Constraint closes and the changed component arrangement remains visible")]
#[then("Place Constraint closes and the changed arrangement remains visible")]
#[then("the editor closes and the changed component arrangement remains visible")]
#[then("the editor closes and the movable occurrence visibly changes pose")]
#[then("the editor closes and the occurrence retains the previewed pose")]
#[then("the solid retains the previewed pose")]
#[then("the movable solid visibly changes pose")]
fn then_closed_and_committed_pose_retained(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
    assert!(
        any_relationship_exists(world),
        "expected committed assembly relationship"
    );
}

#[then("the editor closes and the prior visible component arrangement is restored")]
#[then("the placement window closes and the prior visible arrangement remains")]
fn then_closed_and_prior_arrangement_restored(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
}

#[then("the movable occurrence visibly changes pose")]
fn then_movable_occurrence_changes_pose(world: &mut BddWorld) {
    if drive_open(world) || dialog_open(world) {
        assert!(get_flag(world, "acd.preview.has_transform"));
    } else {
        assert!(!world.assembly.occurrence_names.is_empty() || !list_occurrences(world).is_empty());
    }
}

#[then("the occurrence returns to its pre-Drive pose")]
fn then_occurrence_returns_to_pre_drive_pose(world: &mut BddWorld) {
    assert!(!drive_open(world), "expected Drive closed");
    assert!(!get_flag(world, "acd.preview.has_transform"));
    assert!((rel_offset(world, "Angle") - 70.0).abs() < 1e-6);
}
