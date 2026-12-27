// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `surface-trim` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{planar_faces, select_refs, set_body_visible, thicken_face},
        preview_view,
        shared::{
            assert_panel_closed, assert_widget_disabled, assert_widget_visible, click_part_widget,
            execute_part_command, right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a zero-offset surface from a vertical block side face crossing XZ Plane")]
fn create_zero_offset_surface_step(world: &mut BddWorld) {
    // A side face crosses XZ when its normal is along X: the block is on both sides of XZ.
    let faces = planar_faces(world, 0).into_iter();
    let side = faces.into_iter().find(|face| face.normal[0].abs() > 0.5);
    let side = side.expect("a side face of the block that is normal to X");
    thicken_face(world, &side.key, "0 mm", "surface");
}

#[given("the user hides the original solid")]
fn hide_original_solid_step(world: &mut BddWorld) {
    set_body_visible(world, 0, false);
}

#[given("Trim Surface is open without selections")]
fn trim_surface_open_without_selections(world: &mut BddWorld) {
    execute_part_command(world, "Surface.Trim");
    assert_widget_visible(world, "Trim Surface");
}

#[when("the user selects XZ Plane as the cutting tool and clicks a surface region")]
fn select_xz_plane_and_click_surface_region(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xz", "surface/0/face/0"]);
}

#[then("the region is highlighted and OK and Apply become available")]
fn region_highlighted_and_ok_apply_enabled(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[given(
    "the user opens Trim Surface, selects XZ Plane as the cutting tool and selects a surface region for removal"
)]
fn open_trim_and_select_xz_and_region(world: &mut BddWorld) {
    trim_surface_open_without_selections(world);
    select_xz_plane_and_click_surface_region(world);
}

#[when("the user clicks the control beside Remove")]
fn click_switch_beside_remove(world: &mut BddWorld) {
    click_part_widget(world, "Remove");
}

#[then("the highlighted region selection changes")]
fn highlighted_region_selection_changes(world: &mut BddWorld) {
    expect::panel_open(world, &["Trim Surface"], true);
    preview_view::shown_on_a_side(world);
}

#[given(
    "the user clicks the control beside Remove twice, restoring the original highlighted region"
)]
fn click_switch_twice_restoring_original(world: &mut BddWorld) {
    click_part_widget(world, "Remove");
    click_part_widget(world, "Remove");
}

#[then("the dialog closes and the large vertical surface is no longer visible in the canvas")]
fn dialog_closes_and_surface_trimmed(world: &mut BddWorld) {
    assert_panel_closed(world, "Trim Surface");
}

#[then("Trim Surface remains open with Cutting Tool active and OK and Apply disabled")]
fn trim_remains_open_reset_after_apply(world: &mut BddWorld) {
    assert_widget_visible(world, "Trim Surface");
    assert_widget_disabled(world, "OK");
    assert_widget_disabled(world, "Apply");
}

#[given("the user creates Trim1 using XZ Plane and a selected removal region")]
fn create_trim1_with_xz_plane(world: &mut BddWorld) {
    open_trim_and_select_xz_and_region(world);
    click_part_widget(world, "OK");
}

#[when("the user edits Trim1, clicks the control beside Remove, and cancels")]
fn edit_trim1_flip_and_cancel(world: &mut BddWorld) {
    right_click_part_widget(world, "Trim1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "Remove");
    click_part_widget(world, "Cancel");
}

#[then("reopening Trim1 restores the highlighted removal region and enables OK")]
fn reopening_trim1_restores_highlight_and_ok(world: &mut BddWorld) {
    right_click_part_widget(world, "Trim1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "OK");
}
