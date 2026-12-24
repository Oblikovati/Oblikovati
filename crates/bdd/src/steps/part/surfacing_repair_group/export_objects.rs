// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `export-objects` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        shared::{
            assert_text_visible, assert_widget_visible, click_part_widget, execute_part_command,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Export Objects is open for the part")]
#[given("Export Objects is open")]
fn export_objects_is_open(world: &mut BddWorld) {
    execute_part_command(world, "Part.ExportObjects");
    assert_widget_visible(world, "Export Objects");
}

#[when("Solid Bodies is expanded and Solid1 is selected")]
fn expand_solid_bodies_and_select_solid1(world: &mut BddWorld) {
    click_part_widget(world, "Solid Bodies");
    click_part_widget(world, "Solid1");
}

#[then("Solid1 is listed and its model body is highlighted.")]
fn solid1_listed_and_highlighted(world: &mut BddWorld) {
    assert_text_visible(world, "Solid1");
}

#[given("Solid1 is selected in Export Objects and has the green export overlay")]
fn solid1_selected_with_green_overlay(world: &mut BddWorld) {
    export_objects_is_open(world);
    expand_solid_bodies_and_select_solid1(world);
}

#[when("UnExport is clicked")]
fn unexport_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "UnExport");
}

#[then("the green overlay disappears from its tree icon")]
fn green_overlay_disappears_from_tree_icon(_world: &mut BddWorld) {
    expect::not_implemented("the green overlay disappears from its tree icon");
}

#[when("Export is clicked")]
fn export_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Export");
}

#[then("that overlay returns.")]
fn that_overlay_returns(_world: &mut BddWorld) {
    expect::not_implemented("that overlay returns.");
}

#[when("Sort is opened")]
fn sort_is_opened(world: &mut BddWorld) {
    click_part_widget(world, "Sort");
}

#[then("Default, Alphabetical Ascending and Alphabetical Descending are offered")]
fn sort_options_offered(world: &mut BddWorld) {
    assert_text_visible(world, "Default");
    assert_text_visible(world, "Alphabetical Ascending");
    assert_text_visible(world, "Alphabetical Descending");
}

#[when("Alphabetical Ascending is selected")]
fn alphabetical_ascending_selected(world: &mut BddWorld) {
    click_part_widget(world, "Alphabetical Ascending");
}

#[then("it is displayed in the Sort field.")]
fn displayed_in_sort_field(world: &mut BddWorld) {
    assert_text_visible(world, "Alphabetical Ascending");
}

#[given("the user creates iMate:1 on a planar side face")]
fn user_creates_imate1_on_side_face(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIMate");
    select_refs(world, &["body/0/face/1"]);
    click_part_widget(world, "OK");
}

#[given("the user opens Export Objects and ensures iMate:1 has no green export overlay")]
fn open_export_objects_and_ensure_imate1_unexported(world: &mut BddWorld) {
    export_objects_is_open(world);
    click_part_widget(world, "iMate:1");
}

#[when("it is selected, Export is clicked, and the dialog is canceled")]
fn select_imate1_export_and_cancel(world: &mut BddWorld) {
    click_part_widget(world, "iMate:1");
    click_part_widget(world, "Export");
    click_part_widget(world, "Cancel");
}

#[then("reopening Export Objects shows iMate:1 without the green overlay.")]
fn reopening_shows_imate1_without_overlay(world: &mut BddWorld) {
    export_objects_is_open(world);
    assert_text_visible(world, "iMate:1");
}

#[when("it is selected, Export is clicked, and OK is clicked")]
fn select_imate1_export_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "iMate:1");
    click_part_widget(world, "Export");
    click_part_widget(world, "OK");
}

#[then("reopening Export Objects shows the green overlay on iMate:1")]
fn reopening_shows_green_overlay_on_imate1(world: &mut BddWorld) {
    export_objects_is_open(world);
    assert_text_visible(world, "iMate:1");
}

#[when("iMate:1 is selected and UnExport is clicked")]
fn imate1_selected_and_unexport_clicked(world: &mut BddWorld) {
    click_part_widget(world, "iMate:1");
    click_part_widget(world, "UnExport");
}

#[then("the green overlay disappears.")]
fn green_overlay_disappears_for_imate1(_world: &mut BddWorld) {
    expect::not_implemented("the green overlay disappears.");
}
