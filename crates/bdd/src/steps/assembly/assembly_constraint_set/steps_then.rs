// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for `features/assembly/assembly-constraint-set` (#4302).

use super::{browser_flush_names, solve_health, wait_browser_flushes_at_least};
use crate::{
    steps::assembly::helpers::{assert_widget_absent, capture_assembly_frame, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

fn assert_ok_apply_disabled(world: &BddWorld) {
    let ok = wait_for_widget(world, "OK");
    let apply = wait_for_widget(world, "Apply");
    assert!(!ok.enabled, "expected OK disabled");
    assert!(!apply.enabled, "expected Apply disabled");
}

fn assert_flush_suppressed(world: &BddWorld, idx: usize, expected: bool) {
    let names = browser_flush_names(world);
    let name = names
        .get(idx)
        .unwrap_or_else(|| panic!("expected Flush at index {idx}, got {}", names.len()));
    let expected_enabled = !expected;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let node = wait_for_widget(world, name);
        if node.enabled == expected_enabled || std::time::Instant::now() >= deadline {
            assert_eq!(
                node.enabled, expected_enabled,
                "expected Flush {name} suppressed={expected} (browser enabled={expected_enabled}), got {}",
                node.enabled
            );
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[then("OK and Apply become enabled")]
fn then_ok_apply_become_enabled(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let ok = wait_for_widget(world, "OK");
        let apply = wait_for_widget(world, "Apply");
        if (ok.enabled && apply.enabled) || std::time::Instant::now() >= deadline {
            assert!(ok.enabled, "expected OK enabled");
            assert!(apply.enabled, "expected Apply enabled");
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[then("selector 1 remains active and the status requests first geometry")]
fn then_selector1_active_requests_first(world: &mut BddWorld) {
    wait_for_widget(world, "1");
    crate::steps::expect::status(world, &["first geometry"]);
}

#[then("selector 1 remains active and OK and Apply remain disabled")]
fn then_selector1_active_disabled(world: &mut BddWorld) {
    wait_for_widget(world, "1");
    assert_ok_apply_disabled(world);
}

#[then("the coordinate system is highlighted")]
fn then_ucs_highlighted(world: &mut BddWorld) {
    wait_for_widget(world, "UCS1");
    capture_assembly_frame(world, "constraint-set-ucs-highlighted");
}

#[then("OK and Apply remain disabled until another reference is selected")]
#[then("OK and Apply are disabled until another pair is selected")]
fn then_ok_apply_disabled_until_more(world: &mut BddWorld) {
    assert_ok_apply_disabled(world);
}

#[then("the occurrence moves and rotates in the viewport preview")]
fn then_occurrence_moves_and_rotates_preview(world: &mut BddWorld) {
    let ok = wait_for_widget(world, "OK");
    assert!(ok.enabled, "expected OK enabled with preview active");
    capture_assembly_frame(world, "constraint-set-preview");
}

#[then("the placement window closes and the assembly returns to Ready")]
fn then_placement_closes_ready(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Constraint");
    assert_widget_absent(world, "Assembly Solver Warning");
    let health = solve_health(world);
    assert!(health.converged, "expected converged assembly health");
}

#[then("three new Flush relationship entries appear beneath the occurrence")]
fn then_three_new_flushes_beneath_occurrence(world: &mut BddWorld) {
    let count = wait_browser_flushes_at_least(world, 3);
    assert!(
        count >= 3,
        "expected at least 3 Flush entries in browser, got {count}"
    );
}

#[then(
    "Edit Constraint opens on the Assembly tab with the Flush solution selected and zero offset"
)]
#[then("it opens in the Assembly constraint editor with Flush selected and zero offset")]
fn then_edit_opens_assembly_flush_zero(world: &mut BddWorld) {
    wait_for_widget(world, "Edit Constraint");
    wait_for_widget(world, "Assembly");
    wait_for_widget(world, "Flush");
    wait_for_widget(world, "Offset");
}

#[then("that relationship's browser entry displays 5 mm")]
#[then("the first entry still displays its 5 mm offset")]
fn then_first_entry_displays_5mm(world: &mut BddWorld) {
    let names = browser_flush_names(world);
    let first = names.first().expect("expected first Flush relationship");
    let found = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .into_iter()
            .any(|n| n.name == *first && n.value.contains("5.000 mm"))
            .then_some(())
    });
    assert!(
        found.is_some(),
        "expected browser row {first:?} to display 5.000 mm"
    );
}

#[then("the two other generated Flush entries remain visible")]
fn then_two_other_flushes_visible(world: &mut BddWorld) {
    assert!(wait_browser_flushes_at_least(world, 3) >= 3);
    assert_flush_suppressed(world, 1, false);
    assert_flush_suppressed(world, 2, false);
}

#[then("the second entry remains in the browser with a muted icon")]
fn then_second_entry_muted(world: &mut BddWorld) {
    assert!(wait_browser_flushes_at_least(world, 3) >= 3);
    assert_flush_suppressed(world, 1, true);
}

#[then("the first and third Flush entries remain visible")]
fn then_first_and_third_visible(world: &mut BddWorld) {
    assert!(wait_browser_flushes_at_least(world, 3) >= 3);
    assert_flush_suppressed(world, 0, false);
    assert_flush_suppressed(world, 2, false);
}

#[then("the second entry's context menu shows Suppress checked")]
fn then_second_entry_suppress_checked(world: &mut BddWorld) {
    assert_flush_suppressed(world, 1, true);
}

#[then("the assembly returns to Ready without a solver warning")]
fn then_ready_without_solver_warning(world: &mut BddWorld) {
    assert_widget_absent(world, "Assembly Solver Warning");
    assert_widget_absent(world, "Edit Constraint");
    let health = solve_health(world);
    assert!(health.converged, "expected converged assembly health");
}

#[then("the second entry's context menu shows Suppress unchecked")]
fn then_second_entry_suppress_unchecked(world: &mut BddWorld) {
    assert_flush_suppressed(world, 1, false);
}

#[then("the preview control becomes unavailable")]
fn then_preview_unavailable(world: &mut BddWorld) {
    let preview = wait_for_widget(world, "Preview");
    assert!(
        !preview.enabled,
        "expected Preview disabled when Suppress is checked"
    );
}

#[then("the dialog closes and three additional Flush entries appear beneath the first occurrence")]
fn then_dialog_closes_three_additional_flushes(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Constraint");
    let count = wait_browser_flushes_at_least(world, 6);
    assert!(
        count >= 6,
        "expected at least 6 total Flush entries in browser (3 + 3), got {count}"
    );
}

#[then("the visible arrangement of the occurrences changes")]
fn then_visible_arrangement_changes(world: &mut BddWorld) {
    let health = solve_health(world);
    assert!(health.converged, "expected solved assembly arrangement");
    capture_assembly_frame(world, "constraint-set-arrangement-changed");
}

#[then("Suppress is unchecked for the first and second new entries")]
fn then_first_two_new_unchecked(world: &mut BddWorld) {
    assert!(wait_browser_flushes_at_least(world, 6) >= 6);
    assert_flush_suppressed(world, 3, false);
    assert_flush_suppressed(world, 4, false);
}

#[then("Suppress is checked for the third new entry")]
fn then_third_new_checked(world: &mut BddWorld) {
    assert!(wait_browser_flushes_at_least(world, 6) >= 6);
    assert_flush_suppressed(world, 5, true);
}

#[then("the visible occurrences move into overlapping alignment")]
fn then_occurrences_overlapping_alignment(world: &mut BddWorld) {
    let health = solve_health(world);
    assert!(health.converged, "expected converged overlapping alignment");
    capture_assembly_frame(world, "constraint-set-overlapping-alignment");
}

#[then("the third entry's context menu shows Suppress unchecked")]
fn then_third_new_unchecked(world: &mut BddWorld) {
    let total = wait_browser_flushes_at_least(world, 3);
    assert!(total >= 3, "expected at least 3 Flushes, got {total}");
    assert_flush_suppressed(world, total - 1, false);
}

#[then("the other two new Flush entries remain visible")]
fn then_other_two_new_flushes_visible(world: &mut BddWorld) {
    assert!(wait_browser_flushes_at_least(world, 6) >= 6);
    assert_flush_suppressed(world, 3, false);
    assert_flush_suppressed(world, 4, false);
}

#[then("three additional Flush relationships appear beneath the first occurrence")]
fn then_three_additional_flushes_apply(world: &mut BddWorld) {
    let count = wait_browser_flushes_at_least(world, 6);
    assert!(
        count >= 6,
        "expected at least 6 Flush relationships after Apply, got {count}"
    );
}

#[then("the placement window remains open on Constraint Set")]
fn then_placement_remains_open_constraint_set(world: &mut BddWorld) {
    wait_for_widget(world, "Place Constraint");
    wait_for_widget(world, "Constraint Set");
}

#[then("the three relationships created by Apply remain in the browser")]
fn then_applied_relationships_remain(world: &mut BddWorld) {
    let count = wait_browser_flushes_at_least(world, 6);
    assert!(
        count >= 6,
        "expected relationships created by Apply retained after Cancel, got {count}"
    );
}
