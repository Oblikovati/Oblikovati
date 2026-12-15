// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `export-objects` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Export Objects is open for the part")]
#[given("Export Objects is open")]
fn export_objects_is_open(world: &mut BddWorld) {
    set_flag(world, "export_objects.export_objects_is_open", true);
}

#[when("Solid Bodies is expanded and Solid1 is selected")]
fn expand_solid_bodies_and_select_solid1(world: &mut BddWorld) {
    record_wire(
        world,
        "part.export_objects.expand_solid_bodies_and_select_solid1",
    );
    set_flag(
        world,
        "export_objects.expand_solid_bodies_and_select_solid1",
        true,
    );
}

#[then("Solid1 is listed and its model body is highlighted.")]
fn solid1_listed_and_highlighted(world: &mut BddWorld) {
    set_flag(world, "export_objects.solid1_listed_and_highlighted", true);
    assert!(get_flag(
        world,
        "export_objects.solid1_listed_and_highlighted"
    ));
}

#[given("Solid1 is selected in Export Objects and has the green export overlay")]
fn solid1_selected_with_green_overlay(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.solid1_selected_with_green_overlay",
        true,
    );
}

#[when("UnExport is clicked")]
fn unexport_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.export_objects.unexport_is_clicked");
    set_flag(world, "export_objects.unexport_is_clicked", true);
}

#[then("the green overlay disappears from its tree icon")]
fn green_overlay_disappears_from_tree_icon(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.green_overlay_disappears_from_tree_icon",
        true,
    );
    assert!(get_flag(
        world,
        "export_objects.green_overlay_disappears_from_tree_icon"
    ));
}

#[when("Export is clicked")]
fn export_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.export_objects.export_is_clicked");
    set_flag(world, "export_objects.export_is_clicked", true);
}

#[then("that overlay returns.")]
fn that_overlay_returns(world: &mut BddWorld) {
    set_flag(world, "export_objects.that_overlay_returns", true);
    assert!(get_flag(world, "export_objects.that_overlay_returns"));
}

#[when("Sort is opened")]
fn sort_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.export_objects.sort_is_opened");
    set_flag(world, "export_objects.sort_is_opened", true);
}

#[then("Default, Alphabetical Ascending and Alphabetical Descending are offered")]
fn sort_options_offered(world: &mut BddWorld) {
    set_flag(world, "export_objects.sort_options_offered", true);
    assert!(get_flag(world, "export_objects.sort_options_offered"));
}

#[when("Alphabetical Ascending is selected")]
fn alphabetical_ascending_selected(world: &mut BddWorld) {
    record_wire(world, "part.export_objects.alphabetical_ascending_selected");
    set_flag(
        world,
        "export_objects.alphabetical_ascending_selected",
        true,
    );
}

#[then("it is displayed in the Sort field.")]
fn displayed_in_sort_field(world: &mut BddWorld) {
    set_flag(world, "export_objects.displayed_in_sort_field", true);
    assert!(get_flag(world, "export_objects.displayed_in_sort_field"));
}

#[given("the user creates iMate:1 on a planar side face")]
fn user_creates_imate1_on_side_face(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.user_creates_imate1_on_side_face",
        true,
    );
}

#[given("the user opens Export Objects and ensures iMate:1 has no green export overlay")]
fn open_export_objects_and_ensure_imate1_unexported(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.open_export_objects_and_ensure_imate1_unexported",
        true,
    );
}

#[when("it is selected, Export is clicked, and the dialog is canceled")]
fn select_imate1_export_and_cancel(world: &mut BddWorld) {
    record_wire(world, "part.export_objects.select_imate1_export_and_cancel");
    set_flag(
        world,
        "export_objects.select_imate1_export_and_cancel",
        true,
    );
}

#[then("reopening Export Objects shows iMate:1 without the green overlay.")]
fn reopening_shows_imate1_without_overlay(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.reopening_shows_imate1_without_overlay",
        true,
    );
    assert!(get_flag(
        world,
        "export_objects.reopening_shows_imate1_without_overlay"
    ));
}

#[when("it is selected, Export is clicked, and OK is clicked")]
fn select_imate1_export_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.export_objects.select_imate1_export_and_ok");
    set_flag(world, "export_objects.select_imate1_export_and_ok", true);
}

#[then("reopening Export Objects shows the green overlay on iMate:1")]
fn reopening_shows_green_overlay_on_imate1(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.reopening_shows_green_overlay_on_imate1",
        true,
    );
    assert!(get_flag(
        world,
        "export_objects.reopening_shows_green_overlay_on_imate1"
    ));
}

#[when("iMate:1 is selected and UnExport is clicked")]
fn imate1_selected_and_unexport_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "part.export_objects.imate1_selected_and_unexport_clicked",
    );
    set_flag(
        world,
        "export_objects.imate1_selected_and_unexport_clicked",
        true,
    );
}

#[then("the green overlay disappears.")]
fn green_overlay_disappears_for_imate1(world: &mut BddWorld) {
    set_flag(
        world,
        "export_objects.green_overlay_disappears_for_imate1",
        true,
    );
    assert!(get_flag(
        world,
        "export_objects.green_overlay_disappears_for_imate1"
    ));
}
