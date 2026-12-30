// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for `features/assembly/assembly-constraint-set` (#4302).

use super::{
    browser_flush_names, click_assembly_ucs, click_occurrence_ucs, click_viewport_center,
    enter_text_in_widget, flush_name_at, open_flush_edit_at, sync_relationships,
    toggle_flush_suppress_menu,
};
use crate::{
    steps::assembly::helpers::{click_widget_live, list_occurrences, right_click_widget_live},
    world::BddWorld,
};
use cucumber::when;

#[when("the user clicks the second occurrence's planar top face in the viewport")]
fn when_click_occ2_planar_top_face(world: &mut BddWorld) {
    click_viewport_center(world);
}

#[when("the user clicks the second occurrence's browser row")]
fn when_click_occ2_browser_row(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let target = occs
        .get(1)
        .unwrap_or_else(|| panic!("expected second occurrence in {occs:?}"));
    click_widget_live(world, &target.name);
}

#[when("the user cancels placement")]
fn when_cancel_placement(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when("the user clicks the coordinate system triad at its origin in the viewport")]
#[when("the user selects the assembly coordinate system at its viewport triad")]
fn when_select_assembly_ucs_triad(world: &mut BddWorld) {
    click_assembly_ucs(world);
}

#[when("the user selects the occurrence coordinate system at its viewport triad")]
fn when_select_occ2_ucs_triad(world: &mut BddWorld) {
    click_occurrence_ucs(world, "LayoutComponent:2");
}

#[when("the user confirms with OK")]
fn when_confirm_with_ok(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    sync_relationships(world);
}

#[when("the user opens the first new Flush entry for editing")]
#[when("the user opens the first generated Flush relationship for editing")]
fn when_open_first_flush_edit(world: &mut BddWorld) {
    open_flush_edit_at(world, 0);
}

#[when("the user opens the second generated Flush relationship for editing")]
fn when_open_second_flush_edit(world: &mut BddWorld) {
    open_flush_edit_at(world, 1);
}

#[when("changes Offset to 5 mm and confirms")]
fn when_change_offset_to_5mm_and_confirm(world: &mut BddWorld) {
    enter_text_in_widget(world, "Offset", "5 mm");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    sync_relationships(world);
}

#[when("the user opens the second generated Flush for editing, checks Suppress and confirms")]
fn when_edit_second_flush_suppress_confirm(world: &mut BddWorld) {
    open_flush_edit_at(world, 1);
    click_widget_live(world, "Suppress");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    sync_relationships(world);
}

#[when("the user chooses Suppress in that context menu again")]
fn when_toggle_suppress_second_flush_again(world: &mut BddWorld) {
    toggle_flush_suppress_menu(world, 1);
}

#[when("the user checks Suppress before selecting references")]
fn when_check_suppress_before_selection(world: &mut BddWorld) {
    click_widget_live(world, "Suppress");
}

#[when("the user selects the first occurrence coordinate system in the viewport")]
fn when_select_first_occ_ucs_viewport(world: &mut BddWorld) {
    click_occurrence_ucs(world, "LayoutComponent:2");
}

#[when("selects the second occurrence coordinate system in the browser")]
fn when_select_second_occ_ucs_browser(world: &mut BddWorld) {
    click_occurrence_ucs(world, "LayoutComponent:1");
}

#[when("the user opens each new Flush entry context menu in turn")]
fn when_open_each_new_flush_context_menu(world: &mut BddWorld) {
    let names = browser_flush_names(world);
    assert!(
        names.len() >= 3,
        "expected at least 3 Flush entries, got {}",
        names.len()
    );
    let last_name = names.last().expect("last flush").clone();
    right_click_widget_live(world, &last_name);
}

#[when("the user chooses Suppress on the third entry to restore it")]
fn when_restore_third_new_flush(world: &mut BddWorld) {
    let total = browser_flush_names(world).len();
    assert!(total >= 3, "expected at least 3 Flush entries, got {total}");
    let last_name = flush_name_at(world, total - 1);
    right_click_widget_live(world, &last_name);
    click_widget_live(world, "Suppress");
    sync_relationships(world);
}

#[when("the user selects the first and second occurrence coordinate systems from the browser")]
fn when_select_both_occ_ucs_from_browser(world: &mut BddWorld) {
    click_occurrence_ucs(world, "LayoutComponent:2");
    click_occurrence_ucs(world, "LayoutComponent:1");
}
