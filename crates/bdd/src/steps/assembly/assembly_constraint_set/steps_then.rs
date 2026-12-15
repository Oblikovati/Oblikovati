// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for `features/assembly/assembly-constraint-set` (#4302).

use super::{flush_count, is_flush_suppressed};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv},
    world::BddWorld,
};
use cucumber::then;

#[then("selector 1 remains active and the status requests first geometry")]
fn then_selector1_active_requests_first(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ac.selector"), Some("0"));
    assert!(
        get_kv(world, "ac.prompt")
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains("first")
    );
}

#[then("selector 1 remains active and OK and Apply remain disabled")]
fn then_selector1_active_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ac.selector"), Some("0"));
    assert!(!get_flag(world, "ac.ok_enabled"));
    assert!(!get_flag(world, "ac.apply_enabled"));
}

#[then("the coordinate system is highlighted")]
fn then_ucs_highlighted(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.ucs_highlighted"),
        "expected UCS highlighted in viewport"
    );
}

#[then("OK and Apply remain disabled until another reference is selected")]
#[then("OK and Apply are disabled until another pair is selected")]
fn then_ok_apply_disabled_until_more(world: &mut BddWorld) {
    assert!(!get_flag(world, "ac.ok_enabled"));
    assert!(!get_flag(world, "ac.apply_enabled"));
}

#[then("the occurrence moves and rotates in the viewport preview")]
fn then_occurrence_moves_and_rotates_preview(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.preview_active"),
        "expected active preview"
    );
}

#[then("the placement window closes and the assembly returns to Ready")]
fn then_placement_closes_ready(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "ac.dialog_open"),
        "expected placement window closed"
    );
    assert!(
        !get_flag(world, "ac.conflict_open"),
        "expected no solver conflict"
    );
}

#[then("three new Flush relationship entries appear beneath the occurrence")]
fn then_three_new_flushes_beneath_occurrence(world: &mut BddWorld) {
    assert_eq!(
        flush_count(world),
        3,
        "expected 3 Flush entries beneath occurrence"
    );
}

#[then(
    "Edit Constraint opens on the Assembly tab with the Flush solution selected and zero offset"
)]
#[then("it opens in the Assembly constraint editor with Flush selected and zero offset")]
fn then_edit_opens_assembly_flush_zero(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.dialog_open"),
        "expected Edit Constraint open"
    );
    assert_eq!(get_kv(world, "ac.mode"), Some("Edit"));
    assert_eq!(get_kv(world, "ac.tab"), Some("Assembly"));
    assert_eq!(get_kv(world, "ac.solution"), Some("Flush"));
    assert_eq!(get_kv(world, "ac.value"), Some("0.000 mm"));
}

#[then("that relationship's browser entry displays 5 mm")]
#[then("the first entry still displays its 5 mm offset")]
fn then_first_entry_displays_5mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ac.flush.0.offset"), Some("5.000 mm"));
}

#[then("the two other generated Flush entries remain visible")]
fn then_two_other_flushes_visible(world: &mut BddWorld) {
    assert_eq!(flush_count(world), 3);
    assert!(!is_flush_suppressed(world, 1) && !is_flush_suppressed(world, 2));
}

#[then("the second entry remains in the browser with a muted icon")]
fn then_second_entry_muted(world: &mut BddWorld) {
    assert_eq!(flush_count(world), 3);
    assert!(is_flush_suppressed(world, 1), "expected second Flush muted");
}

#[then("the first and third Flush entries remain visible")]
fn then_first_and_third_visible(world: &mut BddWorld) {
    assert_eq!(flush_count(world), 3);
    assert!(!is_flush_suppressed(world, 0) && !is_flush_suppressed(world, 2));
}

#[then("the second entry's context menu shows Suppress checked")]
fn then_second_entry_suppress_checked(world: &mut BddWorld) {
    assert!(is_flush_suppressed(world, 1));
}

#[then("the assembly returns to Ready without a solver warning")]
fn then_ready_without_solver_warning(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "ac.conflict_open"),
        "expected no solver warning"
    );
    assert!(
        !get_flag(world, "ac.dialog_open"),
        "expected no open constraint dialog"
    );
}

#[then("the second entry's context menu shows Suppress unchecked")]
fn then_second_entry_suppress_unchecked(world: &mut BddWorld) {
    assert!(!is_flush_suppressed(world, 1));
}

#[then("the preview control becomes unavailable")]
fn then_preview_unavailable(world: &mut BddWorld) {
    assert!(get_flag(world, "ac.suppress"), "expected Suppress checked");
    assert!(
        !get_flag(world, "ac.preview_active"),
        "expected preview disabled"
    );
}

#[then("the dialog closes and three additional Flush entries appear beneath the first occurrence")]
fn then_dialog_closes_three_additional_flushes(world: &mut BddWorld) {
    assert!(!get_flag(world, "ac.dialog_open"), "expected dialog closed");
    assert_eq!(
        flush_count(world),
        6,
        "expected 6 total Flush entries (3 + 3)"
    );
}

#[then("the visible arrangement of the occurrences changes")]
fn then_visible_arrangement_changes(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.arrangement_changed"),
        "expected visible arrangement of occurrences to change"
    );
}

#[then("Suppress is unchecked for the first and second new entries")]
fn then_first_two_new_unchecked(world: &mut BddWorld) {
    assert_eq!(flush_count(world), 6);
    assert!(
        !is_flush_suppressed(world, 3),
        "expected 1st new Flush unchecked"
    );
    assert!(
        !is_flush_suppressed(world, 4),
        "expected 2nd new Flush unchecked"
    );
}

#[then("Suppress is checked for the third new entry")]
fn then_third_new_checked(world: &mut BddWorld) {
    assert_eq!(flush_count(world), 6);
    assert!(
        is_flush_suppressed(world, 5),
        "expected 3rd new Flush checked"
    );
}

#[then("the visible occurrences move into overlapping alignment")]
fn then_occurrences_overlapping_alignment(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.overlapping_alignment"),
        "expected visible occurrences in overlapping alignment"
    );
}

#[then("the third entry's context menu shows Suppress unchecked")]
fn then_third_new_unchecked(world: &mut BddWorld) {
    let total = flush_count(world);
    assert!(total >= 3);
    assert!(!is_flush_suppressed(world, total - 1));
}

#[then("the other two new Flush entries remain visible")]
fn then_other_two_new_flushes_visible(world: &mut BddWorld) {
    assert_eq!(flush_count(world), 6);
    assert!(!is_flush_suppressed(world, 3) && !is_flush_suppressed(world, 4));
}

#[then("three additional Flush relationships appear beneath the first occurrence")]
fn then_three_additional_flushes_apply(world: &mut BddWorld) {
    assert!(
        flush_count(world) >= 6,
        "expected additional Flush relationships beneath the first occurrence"
    );
}

#[then("the placement window remains open on Constraint Set")]
fn then_placement_remains_open_constraint_set(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.dialog_open"),
        "expected placement window open"
    );
    assert_eq!(get_kv(world, "ac.tab"), Some("ConstraintSet"));
}

#[then("the three relationships created by Apply remain in the browser")]
fn then_applied_relationships_remain(world: &mut BddWorld) {
    assert!(
        flush_count(world) >= 6,
        "expected relationships created by Apply retained after Cancel"
    );
}
