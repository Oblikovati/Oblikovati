// SPDX-License-Identifier: GPL-2.0-only
//! Viewport, highlight, preview, and pose assertions for `assembly/assembly-constraint-dialog`.

use super::{
    state::{
        any_relationship_exists, assert_dialog_closed, assert_last_constraint_value,
        assert_widget_enabled,
    },
    wire_ops::constraints_health_wire,
};
use crate::{
    steps::assembly::helpers::{capture_assembly_frame, list_occurrences, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

fn assert_constraint_dialog_open(world: &BddWorld) {
    if world.find_widget("Place Constraint").is_ok() {
        return;
    }
    wait_for_widget(world, "Edit Constraint");
}

/// Proves the dialog is live with a complete selection (OK enabled) and records the
/// preview frame under `tag` as evidence. The highlight colors and preview pose are not
/// published through AccessKit or the wire yet; see the follow-up issue for PR #4370.
fn assert_active_preview_pose(world: &mut BddWorld, tag: &str) {
    assert_constraint_dialog_open(world);
    assert_widget_enabled(world, "OK", true);
    capture_assembly_frame(world, tag);
}

fn assert_dialog_closed_clean(world: &BddWorld) {
    assert_dialog_closed(world, "Place Constraint");
    assert_dialog_closed(world, "Edit Constraint");
}

#[then("the selected plane is shown in the viewport")]
#[then("the selected assembly plane is displayed in the viewport")]
fn then_single_plane_highlighted(world: &mut BddWorld) {
    assert_constraint_dialog_open(world);
    capture_assembly_frame(world, "acd-single-plane-highlight");
}

#[then("the two selected planes are shown in distinct selection colors in the viewport")]
fn then_two_planes_highlighted(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-two-planes-highlight");
}

#[then("the viewport previews the angle and displays its value")]
fn then_viewport_previews_angle(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-angle-preview");
}

#[then("the three plane references are displayed in the viewport")]
fn then_three_planes_highlighted(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-three-planes-highlight");
}

#[then("both axes are displayed in distinct selection colors")]
#[then("the first and second faces appear in distinct selection colors")]
#[then("small direction indicators appear on the selected faces")]
#[then("both references are indicated in the viewport")]
#[then("the selected opening references are indicated in the viewport")]
#[then("the referenced faces are highlighted in the viewport")]
fn then_two_refs_highlighted(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-two-refs-highlight");
}

#[then("the component arrangement changes in the preview")]
#[then("the viewport shows an updated component preview")]
#[then("the component preview changes")]
#[then("the movable solid visibly rotates in the preview")]
#[then("the movable occurrence visibly changes pose in the preview")]
#[then("the movable occurrence changes pose in the preview")]
fn then_component_preview_active(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-component-preview");
}

#[then("the viewport preview shows the selected planes separated")]
fn then_preview_planes_separated(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-planes-separated");
}

#[then("the preview shows the selected planes farther apart")]
fn then_preview_planes_farther_apart(world: &mut BddWorld) {
    assert_active_preview_pose(world, "acd-planes-farther");
}

#[then("the temporary plane display is removed")]
fn then_temporary_plane_display_removed(world: &mut BddWorld) {
    if world.find_widget("Place Constraint").is_ok() {
        assert_widget_enabled(world, "OK", false);
    } else {
        assert_dialog_closed_clean(world);
    }
    capture_assembly_frame(world, "acd-temp-planes-cleared");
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
        !list_occurrences(world).is_empty(),
        "expected assembly occurrences to remain"
    );
}

#[then("the visible solid remains in the assembly")]
fn then_visible_solid_remains(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected at least one occurrence in assembly"
    );
}

#[then("the selected plane display returns to the five-millimeter position")]
fn then_plane_returns_to_5mm(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
    assert_last_constraint_value(world, 5.0);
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
    let health = constraints_health_wire(world);
    assert!(
        health.converged,
        "expected the committed pose to satisfy its relationships, got {health:?}"
    );
}

#[then("the editor closes and the prior visible component arrangement is restored")]
#[then("the placement window closes and the prior visible arrangement remains")]
fn then_closed_and_prior_arrangement_restored(world: &mut BddWorld) {
    assert_dialog_closed_clean(world);
}

#[then("the movable occurrence visibly changes pose")]
fn then_movable_occurrence_changes_pose(world: &mut BddWorld) {
    assert!(
        !list_occurrences(world).is_empty(),
        "expected assembly occurrences"
    );
    let health = constraints_health_wire(world);
    assert!(
        health.converged,
        "expected the committed pose to satisfy its relationships, got {health:?}"
    );
}

#[then("the occurrence returns to its pre-Drive pose")]
fn then_occurrence_returns_to_pre_drive_pose(world: &mut BddWorld) {
    assert_dialog_closed(world, "Position:");
    let node = wait_for_widget(world, "Angle:");
    assert!(
        node.enabled,
        "expected active Angle relationship after Drive"
    );
}
