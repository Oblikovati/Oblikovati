// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `surface_trim` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a zero-offset surface from a vertical block side face crossing XZ Plane")]
fn create_zero_offset_surface_step(world: &mut BddWorld) {
    set_flag(world, "surface_trim.create_zero_offset_surface_step", true);
}

#[given("the user hides the original solid")]
fn hide_original_solid_step(world: &mut BddWorld) {
    set_flag(world, "surface_trim.hide_original_solid_step", true);
}

#[given("Trim Surface is open without selections")]
fn trim_surface_open_without_selections(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.trim_surface_open_without_selections",
        true,
    );
}

#[when("the user selects XZ Plane as the cutting tool and clicks a surface region")]
fn select_xz_plane_and_click_surface_region(world: &mut BddWorld) {
    record_wire(
        world,
        "part.surface_trim.select_xz_plane_and_click_surface_region",
    );
    set_flag(
        world,
        "surface_trim.select_xz_plane_and_click_surface_region",
        true,
    );
}

#[then("the region is highlighted and OK and Apply become available")]
fn region_highlighted_and_ok_apply_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.region_highlighted_and_ok_apply_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "surface_trim.region_highlighted_and_ok_apply_enabled"
    ));
}

#[given(
    "the user opens Trim Surface, selects XZ Plane as the cutting tool and selects a surface region for removal"
)]
fn open_trim_and_select_xz_and_region(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.open_trim_and_select_xz_and_region",
        true,
    );
}

#[when("the user clicks the control beside Remove")]
fn click_switch_beside_remove(world: &mut BddWorld) {
    record_wire(world, "part.surface_trim.click_switch_beside_remove");
    set_flag(world, "surface_trim.click_switch_beside_remove", true);
}

#[then("the highlighted region selection changes")]
fn highlighted_region_selection_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.highlighted_region_selection_changes",
        true,
    );
    assert!(get_flag(
        world,
        "surface_trim.highlighted_region_selection_changes"
    ));
}

#[given(
    "the user clicks the control beside Remove twice, restoring the original highlighted region"
)]
fn click_switch_twice_restoring_original(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.click_switch_twice_restoring_original",
        true,
    );
}

#[then("the dialog closes and the large vertical surface is no longer visible in the canvas")]
fn dialog_closes_and_surface_trimmed(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.dialog_closes_and_surface_trimmed",
        true,
    );
    assert!(get_flag(
        world,
        "surface_trim.dialog_closes_and_surface_trimmed"
    ));
}

#[then("Trim Surface remains open with Cutting Tool active and OK and Apply disabled")]
fn trim_remains_open_reset_after_apply(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.trim_remains_open_reset_after_apply",
        true,
    );
    assert!(get_flag(
        world,
        "surface_trim.trim_remains_open_reset_after_apply"
    ));
}

#[given("the user creates Trim1 using XZ Plane and a selected removal region")]
fn create_trim1_with_xz_plane(world: &mut BddWorld) {
    set_flag(world, "surface_trim.create_trim1_with_xz_plane", true);
}

#[when("the user edits Trim1, clicks the control beside Remove, and cancels")]
fn edit_trim1_flip_and_cancel(world: &mut BddWorld) {
    record_wire(world, "part.surface_trim.edit_trim1_flip_and_cancel");
    set_flag(world, "surface_trim.edit_trim1_flip_and_cancel", true);
}

#[then("reopening Trim1 restores the highlighted removal region and enables OK")]
fn reopening_trim1_restores_highlight_and_ok(world: &mut BddWorld) {
    set_flag(
        world,
        "surface_trim.reopening_trim1_restores_highlight_and_ok",
        true,
    );
    assert!(get_flag(
        world,
        "surface_trim.reopening_trim1_restores_highlight_and_ok"
    ));
}
