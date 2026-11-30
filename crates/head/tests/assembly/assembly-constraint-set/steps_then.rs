// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for `assembly/assembly-constraint-set`.
use super::super::*;
use super::setup::*;
use cucumber::then;
use oblikovati_gui::GuiAssemblyConstraintMode;
use oblikovati_model::assembly_constraint::AssemblyConstraintTab;

#[then("selector 1 remains active and the status requests first geometry")]
fn then_selector1_active_requests_first(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.active_selector, 0);
    assert!(
        d.status_prompt.to_lowercase().contains("first"),
        "expected first geometry prompt, got {:?}",
        d.status_prompt
    );
}

#[then("selector 1 remains active and OK and Apply remain disabled")]
fn then_selector1_active_disabled(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.active_selector, 0);
    assert!(!d.ok_enabled);
    assert!(!d.apply_enabled);
}

#[then("the coordinate system is highlighted")]
fn then_ucs_highlighted(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(
        ac.highlighted_refs.iter().any(|r| r.is_ucs()),
        "expected UCS in highlighted_refs"
    );
    assert!(
        world.state().ucs.triads.iter().any(|t| t.highlighted),
        "expected highlighted UCS triad in viewport"
    );
}

#[then("OK and Apply remain disabled until another reference is selected")]
#[then("OK and Apply are disabled until another pair is selected")]
fn then_ok_apply_disabled_until_more(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(!d.ok_enabled);
    assert!(!d.apply_enabled);
}

#[then("the occurrence moves and rotates in the viewport preview")]
fn then_occurrence_moves_and_rotates_preview(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.preview_active, "expected active preview");
    let ac = ac_state(world);
    let preview = ac
        .preview_transforms
        .get("LayoutComponent:2")
        .expect("expected preview transform for LayoutComponent:2");
    // Translation moved from x=6.0 to x=0.0, and rotation changed from identity to Rz(-90 deg).
    assert!(
        preview[3].abs() < 1e-6,
        "expected preview translation x near 0, got {}",
        preview[3]
    );
    assert!(
        preview[0].abs() < 1e-6 && (preview[1] - 1.0).abs() < 1e-6,
        "expected preview 90-degree rotation, got row0=[{}, {}]",
        preview[0],
        preview[1]
    );
}

#[then("the placement window closes and the assembly returns to Ready")]
fn then_placement_closes_ready(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.dialog.is_none(), "expected placement window closed");
    assert!(ac.conflict.is_none(), "expected no solver conflict");
}

#[then("three new Flush relationship entries appear beneath the occurrence")]
fn then_three_new_flushes_beneath_occurrence(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(
        flushes.len(),
        3,
        "expected 3 Flush entries beneath occurrence"
    );
}

#[then(
    "Edit Constraint opens on the Assembly tab with the Flush solution selected and zero offset"
)]
#[then("it opens in the Assembly constraint editor with Flush selected and zero offset")]
fn then_edit_opens_assembly_flush_zero(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(matches!(d.mode, GuiAssemblyConstraintMode::Edit(_)));
    assert_eq!(d.tab, AssemblyConstraintTab::Assembly);
    assert_eq!(d.type_index, 0);
    assert_eq!(d.solution, 1, "expected Flush solution selected");
    assert_eq!(d.value_text, "0.000 mm");
}

#[then("that relationship's browser entry displays 5 mm")]
#[then("the first entry still displays its 5 mm offset")]
fn then_first_entry_displays_5mm(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let first = flushes.first().expect("expected first generated Flush");
    assert!((first.offset - 5.0).abs() < 1e-6);
    assert!(
        first.display_label.contains("5.000 mm"),
        "expected 5 mm in display label, got {:?}",
        first.display_label
    );
}

#[then("the two other generated Flush entries remain visible")]
fn then_two_other_flushes_visible(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 3);
    assert!(!flushes[1].suppressed && !flushes[2].suppressed);
}

#[then("the second entry remains in the browser with a muted icon")]
fn then_second_entry_muted(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 3);
    assert!(
        flushes[1].suppressed,
        "expected second Flush suppressed/muted"
    );
}

#[then("the first and third Flush entries remain visible")]
fn then_first_and_third_visible(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 3);
    assert!(!flushes[0].suppressed && !flushes[2].suppressed);
}

#[then("the second entry's context menu shows Suppress checked")]
fn then_second_entry_suppress_checked(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert!(flushes[1].suppressed);
}

#[then("the assembly returns to Ready without a solver warning")]
fn then_ready_without_solver_warning(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.conflict.is_none(), "expected no solver warning");
    assert!(ac.dialog.is_none(), "expected no open constraint dialog");
}

#[then("the second entry's context menu shows Suppress unchecked")]
fn then_second_entry_suppress_unchecked(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert!(!flushes[1].suppressed);
}

#[then("the preview control becomes unavailable")]
fn then_preview_unavailable(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.suppress, "expected Suppress checked");
    assert!(
        !d.preview_active,
        "expected preview disabled when suppressed"
    );
}

#[then("the dialog closes and three additional Flush entries appear beneath the first occurrence")]
fn then_dialog_closes_three_additional_flushes(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.dialog.is_none(), "expected dialog closed");
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 6, "expected 6 total Flush entries (3 + 3)");
}

#[then("the visible arrangement of the occurrences changes")]
fn then_visible_arrangement_changes(world: &mut ApplicationWorld) {
    let occ2 = occurrence_transform(world, "LayoutComponent:2");
    // Rotated back from Rz(-90 deg) to identity while still offset X = 5.0 until 3rd Flush restored.
    assert!(
        (occ2[0] - 1.0).abs() < 1e-6 && (occ2[3] - 5.0).abs() < 1e-6,
        "expected rotated-back arrangement with X=5.0, got [{}, {}, {}, {}]",
        occ2[0],
        occ2[1],
        occ2[2],
        occ2[3]
    );
}

#[then("Suppress is unchecked for the first and second new entries")]
fn then_first_two_new_unchecked(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 6);
    assert!(!flushes[3].suppressed, "expected 1st new Flush unchecked");
    assert!(!flushes[4].suppressed, "expected 2nd new Flush unchecked");
}

#[then("Suppress is checked for the third new entry")]
fn then_third_new_checked(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 6);
    assert!(flushes[5].suppressed, "expected 3rd new Flush checked");
}

#[then("the visible occurrences move into overlapping alignment")]
fn then_occurrences_overlapping_alignment(world: &mut ApplicationWorld) {
    let occ1 = occurrence_transform(world, "LayoutComponent:1");
    let occ2 = occurrence_transform(world, "LayoutComponent:2");
    for idx in 0..16 {
        assert!(
            (occ1[idx] - occ2[idx]).abs() < 1e-6,
            "expected overlapping transforms at cell {idx}: occ1={}, occ2={}",
            occ1[idx],
            occ2[idx]
        );
    }
}

#[then("the third entry's context menu shows Suppress unchecked")]
fn then_third_new_unchecked(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert!(!flushes.last().expect("expected 3rd new Flush").suppressed);
}

#[then("the other two new Flush entries remain visible")]
fn then_other_two_new_flushes_visible(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 6);
    assert!(!flushes[3].suppressed && !flushes[4].suppressed);
}

#[then("three additional Flush relationships appear beneath the first occurrence")]
fn then_three_additional_flushes_apply(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(
        flushes.len(),
        9,
        "expected 9 total Flush entries (3 + 3 + 3)"
    );
}

#[then("the placement window remains open on Constraint Set")]
fn then_placement_remains_open_constraint_set(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.tab, AssemblyConstraintTab::ConstraintSet);
}

#[then("the three relationships created by Apply remain in the browser")]
fn then_applied_relationships_remain(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(
        flushes.len(),
        9,
        "expected 9 Flush entries retained after Cancel"
    );
}
