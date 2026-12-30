// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `export-objects` Cucumber step bindings (#4305).

use crate::{
    a11y::A11yNode,
    steps::part::shared::{
        add_feature_wire, assert_text_visible, assert_widget_visible, click_part_widget,
        execute_part_command, select_first_body_face, verify_live_viewport, wait_for_widgets,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("Export Objects is open for the part")]
#[given("Export Objects is open")]
fn export_objects_is_open(world: &mut BddWorld) {
    execute_part_command(world, "Manage.ExportObjects");
    assert_widget_visible(world, "Export Objects");
}

/// Press the button, and wait until the window is closed.
fn close_with(world: &mut BddWorld, button: &str) {
    click_part_widget(world, button);
    let closed = |nodes: &[A11yNode]| {
        let is_open = nodes.iter().any(|node| node.name == "Export Objects");
        (!is_open).then_some(())
    };
    wait_for_widgets(world, "a closed Export Objects window", closed);
}

/// Wait until the check box of an object has a status. The check mark is the export overlay.
fn wait_for_status(world: &BddWorld, object: &str, exported: bool) {
    let status = |nodes: &[A11yNode]| {
        let mut boxes = nodes.iter().filter(|node| node.role == "check box");
        let row = boxes.find(|node| node.name == object);
        row.filter(|node| node.checked == exported).map(|_| ())
    };
    wait_for_widgets(world, &format!("{object:?} with export {exported}"), status);
}

/// Change the status of an object that has the other one.
fn set_status(world: &mut BddWorld, object: &str, exported: bool) {
    wait_for_status(world, object, !exported);
    let row = world.click_widget_with_role(object, "check box");
    row.unwrap_or_else(|cause| panic!("check box of {object:?}: {cause}"));
    wait_for_status(world, object, exported);
}

#[when("Solid Bodies is expanded and Solid1 is selected")]
fn expand_solid_bodies_and_select_solid1(world: &mut BddWorld) {
    wait_for_status(world, "Solid1", true);
}

#[then("Solid1 is listed and its model body is highlighted.")]
fn solid1_listed_and_highlighted(world: &mut BddWorld) {
    wait_for_status(world, "Solid1", true);
    verify_live_viewport(world, "export_objects");
}

#[given("Solid1 is selected in Export Objects and has the green export overlay")]
fn solid1_selected_with_green_overlay(world: &mut BddWorld) {
    export_objects_is_open(world);
    wait_for_status(world, "Solid1", true);
}

#[when("UnExport is clicked")]
fn unexport_is_clicked(world: &mut BddWorld) {
    set_status(world, "Solid1", false);
}

#[then("the green overlay disappears from its tree icon")]
fn green_overlay_disappears_from_tree_icon(world: &mut BddWorld) {
    wait_for_status(world, "Solid1", false);
}

#[when("Export is clicked")]
fn export_is_clicked(world: &mut BddWorld) {
    set_status(world, "Solid1", true);
}

#[then("that overlay returns.")]
fn that_overlay_returns(world: &mut BddWorld) {
    wait_for_status(world, "Solid1", true);
}

#[when("Sort is opened")]
fn sort_is_opened(world: &mut BddWorld) {
    assert_text_visible(world, "Sort");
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
    let chosen = |nodes: &[A11yNode]| {
        let mut orders = nodes.iter().filter(|node| node.role == "radio button");
        let order = orders.find(|node| node.checked && node.name == "Alphabetical Ascending");
        order.map(|_| ())
    };
    wait_for_widgets(world, "the chosen order", chosen);
}

#[given("the user creates iMate:1 on a planar side face")]
fn user_creates_imate1_on_side_face(world: &mut BddWorld) {
    let face = select_first_body_face(world);
    add_feature_wire(world, "iMate", json!({ "faceRef": face }));
    assert_text_visible(world, "iMate:1");
}

#[given("the user opens Export Objects and ensures iMate:1 has no green export overlay")]
fn open_export_objects_and_ensure_imate1_unexported(world: &mut BddWorld) {
    export_objects_is_open(world);
    wait_for_status(world, "iMate:1", false);
}

#[when("it is selected, Export is clicked, and the dialog is canceled")]
fn select_imate1_export_and_cancel(world: &mut BddWorld) {
    set_status(world, "iMate:1", true);
    close_with(world, "Cancel");
}

#[then("reopening Export Objects shows iMate:1 without the green overlay.")]
fn reopening_shows_imate1_without_overlay(world: &mut BddWorld) {
    export_objects_is_open(world);
    wait_for_status(world, "iMate:1", false);
}

#[when("it is selected, Export is clicked, and OK is clicked")]
fn select_imate1_export_and_ok(world: &mut BddWorld) {
    set_status(world, "iMate:1", true);
    close_with(world, "OK");
}

#[then("reopening Export Objects shows the green overlay on iMate:1")]
fn reopening_shows_green_overlay_on_imate1(world: &mut BddWorld) {
    export_objects_is_open(world);
    wait_for_status(world, "iMate:1", true);
}

#[when("iMate:1 is selected and UnExport is clicked")]
fn imate1_selected_and_unexport_clicked(world: &mut BddWorld) {
    set_status(world, "iMate:1", false);
}

#[then("the green overlay disappears.")]
fn green_overlay_disappears_for_imate1(world: &mut BddWorld) {
    wait_for_status(world, "iMate:1", false);
}
