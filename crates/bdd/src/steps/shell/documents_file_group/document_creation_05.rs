// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the template gallery scrolls down")]
fn named_navigation_gallery_scrolled_down(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.gallery_scrolled_down.158",
    );
}

#[given(
    "the user sizes the chooser so the gallery has a horizontal scrollbar and moves it to its leftmost position"
)]
fn named_navigation_narrow_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.narrow_chooser.159",
    );
}

#[given("the Part group begins with Sheet Metal (DIN) and ends with Standard (mm)")]
fn named_navigation_part_endpoints(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.part_endpoints.160",
    );
}

#[given("the Assembly group begins with Mold Design (DIN) and ends with Weldment (JIS)")]
fn named_navigation_assembly_endpoints(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.assembly_endpoints.161",
    );
}

#[when("the user selects Mold Design (mm) in the Assembly group")]
fn named_navigation_select_mold_assembly(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.select_mold_assembly.162",
    );
}

#[then("Weldment (JIS) is selected and identified in the details pane")]
fn named_navigation_weldment_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.weldment_selected.163",
    );
}

#[then("Mold Design (DIN) is selected and identified in the details pane")]
fn named_navigation_mold_din_selected(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.mold_din_selected.164",
    );
}

#[when("the user selects Standard (mm) and presses Right")]
fn named_navigation_press_right_on_last_tile(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.press_right_on_last_tile.165",
    );
}

#[then("Standard (mm) remains selected and identified in the details pane")]
#[then("Standard (mm) is selected and identified in the details pane")]
fn named_navigation_remains_last(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.remains_last.166",
    );
}

#[then("the gallery scroll position advances within the Part group")]
fn named_navigation_moves_toward_the_right(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.moves_toward_the_right.167",
    );
}

#[then("Standard (DIN) is selected and identified in the details pane")]
fn named_navigation_identifies_standard_din(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.identifies_standard_din.168",
    );
}

#[when("the user presses Home and then Left")]
fn named_navigation_home_then_left(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "named_navigation.home_then_left.169",
    );
}

#[then("Sheet Metal (DIN) remains selected and identified in the details pane")]
#[then("Sheet Metal (DIN) is selected and identified in the details pane")]
fn named_navigation_remains_first(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.remains_first.170",
    );
}

#[then("the gallery returns to its leftmost horizontal position")]
fn named_navigation_at_leftmost_position(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "named_navigation.at_leftmost_position.171",
    );
}

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-layout-candidate.opj` as its active project"
)]
fn populated_layout_load_layout_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.load_layout_project.172",
    );
}

#[given("the active document is `fixtures/cad/document-opening/OpenPart.opd` in the MCAD Software")]
fn populated_layout_open_part_for_layout(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.open_part_for_layout.173",
    );
}

#[given(
    "a disposable copy of `fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd` is active"
)]
fn populated_layout_open_disposable_layout_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.open_disposable_layout_part.174",
    );
}

#[given(
    "disposable copies of `fixtures/cad/document-creation-layout-candidate/English/layout-data/extrusion/extrusion-rect-8mm.opd` and `fixtures/cad/document-creation-layout-candidate/English/layout-data/alternate-component.opd` are open in the same session"
)]
fn populated_layout_open_both_layout_parts(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.open_both_layout_parts.175",
    );
}

#[given("each part has been updated and then edited so that it needs updating again")]
fn populated_layout_mark_both_layout_parts(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.mark_both_layout_parts.176",
    );
}

#[given("the file-selection dialog can access the alternate part")]
fn populated_layout_alternate_layout_part_exists(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.alternate_layout_part_exists.177",
    );
}

#[given("the active part has been updated and then edited so that it needs updating again")]
fn populated_layout_mark_part_update_needed(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.mark_part_update_needed.178",
    );
}

#[given(
    "`fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd` is available as the populated inch assembly layout"
)]
fn populated_layout_populated_layout_is_available(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.populated_layout_is_available.179",
    );
}

#[given(
    "`fixtures/cad/document-creation-layout-candidate/English/Populated Layout.odd` is available as a drawing layout with a view and parts list"
)]
fn populated_layout_saved_layout_is_available(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.saved_layout_is_available.180",
    );
}

#[given("the user selects the assembly layout and opens its component-selection dialog")]
fn populated_layout_open_layout_component_dialog(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.open_layout_component_dialog.181",
    );
}

#[when("the user selects the drawing template and populated layout")]
fn populated_layout_select_populated_layout(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.select_populated_layout.182",
    );
}

#[given("the dialog displays the active part")]
#[then("the component-selection dialog displays the proposed component")]
fn populated_layout_expect_active_component_name(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.expect_active_component_name.183",
    );
}

#[when("the user confirms that component in the component-selection dialog")]
#[when("the user confirms the selected component")]
fn populated_layout_confirm_component(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "populated_layout.confirm_component.184",
    );
}

#[then("a message identifies the component as needing an update")]
fn populated_layout_component_needs_update(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.component_needs_update.185",
    );
}

#[then("a message identifies the selected component as needing an update")]
fn populated_layout_selected_component_needs_update(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.selected_component_needs_update.186",
    );
}

#[then("the message says the drawing reflects the model's non-updated state")]
fn populated_layout_stale_layout_message(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.stale_layout_message.187",
    );
}

#[then("the message includes a display preference and an OK control")]
fn populated_layout_stale_layout_controls(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.stale_layout_controls.188",
    );
}

#[then("its sheet displays a border, title block and parts list")]
fn populated_layout_populated_sheet(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.populated_sheet.189",
    );
}

#[then("the drawing browser lists a parts list and a view referencing the component")]
fn populated_layout_browser_shows_proposed_component(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.browser_shows_proposed_component.190",
    );
}

#[then("a new drawing becomes active")]
fn populated_layout_alternate_drawing_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.alternate_drawing_active.191",
    );
}

#[then("its parts list identifies the selected component")]
fn populated_layout_parts_list_names_alternate(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.parts_list_names_alternate.192",
    );
}

#[then("its browser contains a view referencing the selected component")]
fn populated_layout_browser_shows_alternate_component(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "populated_layout.browser_shows_alternate_component.193",
    );
}
