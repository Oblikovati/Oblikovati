// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/file-menu` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open and active in the MCAD Software")]
fn appearance_contract_saved_part_with_closed_menu(world: &mut BddWorld) {
    step_op(
        world,
        "file_menu",
        "appearance_contract.saved_part_with_closed_menu.1",
    );
}

#[then("the File tab displays an active highlight while the menu overlay is open")]
fn appearance_contract_file_trigger_is_active(world: &mut BddWorld) {
    step_check(
        world,
        "file_menu",
        "appearance_contract.file_trigger_is_active.2",
    );
}

#[then(
    "Options and Exit display leading icons aligned to the same row height and text column as New through Close"
)]
fn appearance_contract_footer_matches_command_rows(world: &mut BddWorld) {
    step_check(
        world,
        "file_menu",
        "appearance_contract.footer_matches_command_rows.3",
    );
}

#[then(
    "the currently active Recent ordering option is visually distinguished from inactive ordering controls"
)]
fn appearance_contract_ordering_retains_its_accent(world: &mut BddWorld) {
    step_check(
        world,
        "file_menu",
        "appearance_contract.ordering_retains_its_accent.4",
    );
}

#[then("the File menu overlay renders with floating elevation shadow over the workspace")]
fn appearance_contract_shadow_darkens_the_workspace(world: &mut BddWorld) {
    step_check(
        world,
        "file_menu",
        "appearance_contract.shadow_darkens_the_workspace.5",
    );
}

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open and saved in the MCAD Software")]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` has been opened in the MCAD Software and is listed in recent documents"
)]
fn saved_part_named_saved_part(world: &mut BddWorld) {
    step_op(world, "file_menu", "saved_part.named_saved_part.6");
}

#[given("`fixtures/cad/workspace-layout-native.opd` is open and saved in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` has been opened in the MCAD Software and is listed in recent documents"
)]
fn saved_part_current_named_saved_part(world: &mut BddWorld) {
    step_op(world, "file_menu", "saved_part.current_named_saved_part.7");
}

#[given("Home is active with at least one recent document visible")]
fn saved_part_home_with_recent_part(world: &mut BddWorld) {
    step_op(world, "file_menu", "saved_part.home_with_recent_part.8");
}

#[given("the user selects File")]
#[when("I select File")]
#[when("the user selects File")]
fn steps_select_file(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.select_file.9");
}

#[then("a menu opens with New, Open, Save, Save As, Export, Print and Close entries")]
fn steps_menu_entries(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.menu_entries.10");
}

#[then("a recent-documents region is visible")]
fn steps_recent_documents(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.recent_documents.11");
}

#[then("the model workspace remains visible behind the menu")]
fn steps_workspace_behind_menu(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.workspace_behind_menu.12");
}

#[then("the menu also shows Share, Manage and document properties entries")]
fn steps_more_entries(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.more_entries.13");
}

#[then("application options and an exit control appear at the bottom of the menu")]
fn steps_bottom_controls(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.bottom_controls.14");
}

#[given("an empty part document is active in the MCAD Software")]
fn steps_empty_part(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.empty_part.15");
}

#[given("the File menu is open")]
fn steps_file_menu_open(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.file_menu_open.16");
}

#[when("the user press Escape")]
fn steps_press_escape(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.press_escape.17");
}

#[when("I click an empty area of the viewport outside the menu")]
#[when("the user clicks an empty area of the viewport outside the menu")]
fn steps_click_outside(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.click_outside.18");
}

#[then("the File menu and recent-documents region close")]
#[then("the File menu closes")]
fn steps_file_menu_closed(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.file_menu_closed.19");
}

#[then("the same part document remains active")]
#[then("the same drawing document remains active")]
fn steps_same_document(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.same_document.20");
}

#[given("a drawing document is active in the MCAD Software")]
fn steps_drawing_active(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.drawing_active.21");
}

#[then(
    "the menu shows New, Open, Save, Save As, Export, Share, Manage, document properties, Print and Close entries"
)]
fn steps_drawing_menu_entries(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.drawing_menu_entries.22");
}

#[then("the drawing sheet remains visible around the menu")]
fn steps_sheet_around_menu(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.sheet_around_menu.23");
}

#[given("that opened part is listed in recent documents")]
fn steps_opened_part_is_recent(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.opened_part_is_recent.24");
}

#[given("recent documents are available")]
fn steps_recent_available(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.recent_available.25");
}

#[then("the recent-documents region shows an ordering control labeled By Ordered List")]
fn steps_ordering_control(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.ordering_control.26");
}

#[then("a separate display control is visible beside it")]
fn steps_display_control(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.display_control.27");
}

#[then("each visible recent-document row shows a document-type symbol and name on the left")]
fn steps_row_left(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.row_left.28");
}

#[then("each visible row shows a pin control on the right")]
fn steps_row_pin(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.row_pin.29");
}

#[then("the active part remains visible around the menu")]
fn steps_part_around_menu(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.part_around_menu.30");
}

#[then("the region lists document names with document-type symbols and pin controls")]
fn steps_recent_rows_with_controls(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.recent_rows_with_controls.31");
}

#[when("I press Alt+F to open the File menu")]
#[when("the user presses Alt+F to open the File menu")]
fn steps_open_file_with_alt_f(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.open_file_with_alt_f.32");
}

#[given("the pointer is positioned over the New command location")]
fn steps_pointer_over_new_location(world: &mut BddWorld) {
    step_op(world, "file_menu", "steps.pointer_over_new_location.33");
}

#[then("the New submenu is displayed")]
fn steps_new_submenu_displayed(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.new_submenu_displayed.34");
}

#[then("the submenu describes creating a file from the available templates")]
fn steps_new_description(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.new_description.35");
}

#[then("it lists Assembly, Weldment, Drawing, Part, Sheet Metal and Presentation")]
fn steps_new_document_types(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.new_document_types.36");
}

#[then("Drawing displays a disclosure indicator")]
fn steps_drawing_disclosure(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.drawing_disclosure.37");
}

#[then("the active part remains visible behind the menu")]
fn steps_part_behind_new_menu(world: &mut BddWorld) {
    step_check(world, "file_menu", "steps.part_behind_new_menu.38");
}

#[then("no document type has been activated")]
fn steps_new_menu_does_not_create_a_document(world: &mut BddWorld) {
    step_check(
        world,
        "file_menu",
        "steps.new_menu_does_not_create_a_document.39",
    );
}
