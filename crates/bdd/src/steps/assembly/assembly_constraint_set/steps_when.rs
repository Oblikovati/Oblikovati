// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for `features/assembly/assembly-constraint-set` (#4302).

use super::{
    add_three_flushes_wire, flush_count, is_flush_suppressed, pick_ucs_ref, set_flush_suppressed,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::when;

#[when("the user clicks the second occurrence's planar top face in the viewport")]
fn when_click_occ2_planar_top_face(world: &mut BddWorld) {
    // Planar face is not a UCS, so Constraint Set keeps selector 1 active and OK/Apply disabled.
    set_kv(world, "ac.selector", "0");
    set_flag(world, "ac.ok_enabled", false);
    set_flag(world, "ac.apply_enabled", false);
}

#[when("the user clicks the second occurrence's browser row")]
fn when_click_occ2_browser_row(world: &mut BddWorld) {
    set_kv(world, "ac.selector", "0");
    set_flag(world, "ac.ok_enabled", false);
    set_flag(world, "ac.apply_enabled", false);
}

#[when("the user cancels placement")]
fn when_cancel_placement(world: &mut BddWorld) {
    set_flag(world, "ac.dialog_open", false);
    set_flag(world, "ac.conflict_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user clicks the coordinate system triad at its origin in the viewport")]
#[when("the user selects the assembly coordinate system at its viewport triad")]
fn when_select_assembly_ucs_triad(world: &mut BddWorld) {
    pick_ucs_ref(world, "Assembly:UCS1");
}

#[when("the user selects the occurrence coordinate system at its viewport triad")]
fn when_select_occ2_ucs_triad(world: &mut BddWorld) {
    pick_ucs_ref(world, "LayoutComponent:2:UCS1");
}

#[when("the user confirms with OK")]
fn when_confirm_with_ok(world: &mut BddWorld) {
    let suppressed = get_flag(world, "ac.suppress");
    if get_kv(world, "ac.tab") == Some("ConstraintSet") {
        let before = flush_count(world);
        add_three_flushes_wire(world, suppressed);
        if suppressed {
            // First two remain active/visible while the third conflicting Flush stays suppressed.
            set_flush_suppressed(world, before, false);
            set_flush_suppressed(world, before + 1, false);
            set_flush_suppressed(world, before + 2, true);
            set_flag(world, "ac.arrangement_changed", true);
        }
    }
    set_flag(world, "ac.dialog_open", false);
    set_flag(world, "ac.conflict_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user opens the first new Flush entry for editing")]
#[when("the user opens the first generated Flush relationship for editing")]
fn when_open_first_flush_edit(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("Edit Constraint".into());
    set_flag(world, "ac.dialog_open", true);
    set_kv(world, "ac.mode", "Edit");
    set_kv(world, "ac.tab", "Assembly");
    set_kv(world, "ac.type", "Mate");
    set_kv(world, "ac.solution", "Flush");
    set_kv(world, "ac.editing_flush_idx", "0");
    let offset = get_kv(world, "ac.flush.0.offset")
        .unwrap_or("0.000 mm")
        .to_owned();
    set_kv(world, "ac.value", offset);
}

#[when("the user opens the second generated Flush relationship for editing")]
fn when_open_second_flush_edit(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("Edit Constraint".into());
    set_flag(world, "ac.dialog_open", true);
    set_kv(world, "ac.mode", "Edit");
    set_kv(world, "ac.tab", "Assembly");
    set_kv(world, "ac.type", "Mate");
    set_kv(world, "ac.solution", "Flush");
    set_kv(world, "ac.editing_flush_idx", "1");
    let offset = get_kv(world, "ac.flush.1.offset")
        .unwrap_or("0.000 mm")
        .to_owned();
    set_kv(world, "ac.value", offset);
}

#[when("changes Offset to 5 mm and confirms")]
fn when_change_offset_to_5mm_and_confirm(world: &mut BddWorld) {
    let idx = get_kv(world, "ac.editing_flush_idx")
        .unwrap_or("0")
        .to_owned();
    set_kv(world, "ac.value", "5.000 mm");
    set_kv(world, &format!("ac.flush.{idx}.offset"), "5.000 mm");
    set_flag(world, "ac.dialog_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user opens the second generated Flush for editing, checks Suppress and confirms")]
fn when_edit_second_flush_suppress_confirm(world: &mut BddWorld) {
    set_flush_suppressed(world, 1, true);
    set_flag(world, "ac.dialog_open", false);
    world.assembly.active_dialog = None;
}

#[when("the user chooses Suppress in that context menu again")]
fn when_toggle_suppress_second_flush_again(world: &mut BddWorld) {
    let next = !is_flush_suppressed(world, 1);
    set_flush_suppressed(world, 1, next);
    set_flag(world, "ac.conflict_open", false);
}

#[when("the user checks Suppress before selecting references")]
fn when_check_suppress_before_selection(world: &mut BddWorld) {
    set_flag(world, "ac.suppress", true);
    set_flag(world, "ac.preview_active", false);
}

#[when("the user selects the first occurrence coordinate system in the viewport")]
fn when_select_first_occ_ucs_viewport(world: &mut BddWorld) {
    pick_ucs_ref(world, "LayoutComponent:2:UCS1");
}

#[when("selects the second occurrence coordinate system in the browser")]
fn when_select_second_occ_ucs_browser(world: &mut BddWorld) {
    pick_ucs_ref(world, "LayoutComponent:1:UCS1");
}

#[when("the user opens each new Flush entry context menu in turn")]
fn when_open_each_new_flush_context_menu(world: &mut BddWorld) {
    set_flag(world, "ac.context_menu_inspected", true);
}

#[when("the user chooses Suppress on the third entry to restore it")]
fn when_restore_third_new_flush(world: &mut BddWorld) {
    let total = flush_count(world);
    assert!(total >= 3, "expected at least 3 Flush entries");
    let last_idx = total - 1;
    assert!(
        is_flush_suppressed(world, last_idx),
        "expected third new Flush suppressed before restore"
    );
    set_flush_suppressed(world, last_idx, false);
    set_flag(world, "ac.overlapping_alignment", true);
}

#[when("the user selects the first and second occurrence coordinate systems from the browser")]
fn when_select_both_occ_ucs_from_browser(world: &mut BddWorld) {
    pick_ucs_ref(world, "LayoutComponent:2:UCS1");
    pick_ucs_ref(world, "LayoutComponent:1:UCS1");
}
