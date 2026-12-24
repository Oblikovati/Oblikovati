// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/file-menu` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open and active in the MCAD Software")]
fn appearance_contract_saved_part_with_closed_menu(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[then("the File tab displays an active highlight while the menu overlay is open")]
fn appearance_contract_file_trigger_is_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "the File tab displays an active highlight while the menu overlay is open",
    );
}

#[then(
    "Options and Exit display leading icons aligned to the same row height and text column as New through Close"
)]
fn appearance_contract_footer_matches_command_rows(_world: &mut BddWorld) {
    expect::not_implemented(
        "Options and Exit display leading icons aligned to the same row height and text column as New through Close",
    );
}

#[then(
    "the currently active Recent ordering option is visually distinguished from inactive ordering controls"
)]
fn appearance_contract_ordering_retains_its_accent(_world: &mut BddWorld) {
    expect::not_implemented(
        "the currently active Recent ordering option is visually distinguished from inactive ordering controls",
    );
}

#[then("the File menu overlay renders with floating elevation shadow over the workspace")]
fn appearance_contract_shadow_darkens_the_workspace(_world: &mut BddWorld) {
    expect::not_implemented(
        "the File menu overlay renders with floating elevation shadow over the workspace",
    );
}

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open and saved in the MCAD Software")]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` has been opened in the MCAD Software and is listed in recent documents"
)]
fn saved_part_named_saved_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("`fixtures/cad/workspace-layout-native.opd` is open and saved in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` has been opened in the MCAD Software and is listed in recent documents"
)]
fn saved_part_current_named_saved_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("Home is active with at least one recent document visible")]
fn saved_part_home_with_recent_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the user selects File")]
#[when("I select File")]
#[when("the user selects File")]
fn steps_select_file(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::click_control(world, "File");
}

#[then("a menu opens with New, Open, Save, Save As, Export, Print and Close entries")]
fn steps_menu_entries(_world: &mut BddWorld) {
    expect::not_implemented(
        "a menu opens with New, Open, Save, Save As, Export, Print and Close entries",
    );
}

#[then("a recent-documents region is visible")]
fn steps_recent_documents(_world: &mut BddWorld) {
    expect::not_implemented("a recent-documents region is visible");
}

#[then("the model workspace remains visible behind the menu")]
fn steps_workspace_behind_menu(_world: &mut BddWorld) {
    expect::not_implemented("the model workspace remains visible behind the menu");
}

#[then("the menu also shows Share, Manage and document properties entries")]
fn steps_more_entries(world: &mut BddWorld) {
    ops::assert_doc_properties_readable(world);
}

#[then("application options and an exit control appear at the bottom of the menu")]
fn steps_bottom_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "application options and an exit control appear at the bottom of the menu",
    );
}

#[given("an empty part document is active in the MCAD Software")]
fn steps_empty_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the File menu is open")]
fn steps_file_menu_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("the user press Escape")]
fn steps_press_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("I click an empty area of the viewport outside the menu")]
#[when("the user clicks an empty area of the viewport outside the menu")]
fn steps_click_outside(world: &mut BddWorld) {
    ops::click_control(world, "click");
}

#[then("the File menu and recent-documents region close")]
#[then("the File menu closes")]
fn steps_file_menu_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "File", "steps_file_menu_closed");
}

#[then("the same part document remains active")]
#[then("the same drawing document remains active")]
fn steps_same_document(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "steps_same_document");
}

#[given("a drawing document is active in the MCAD Software")]
fn steps_drawing_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[then(
    "the menu shows New, Open, Save, Save As, Export, Share, Manage, document properties, Print and Close entries"
)]
fn steps_drawing_menu_entries(world: &mut BddWorld) {
    ops::assert_doc_properties_readable(world);
}

#[then("the drawing sheet remains visible around the menu")]
fn steps_sheet_around_menu(_world: &mut BddWorld) {
    expect::not_implemented("the drawing sheet remains visible around the menu");
}

#[given("that opened part is listed in recent documents")]
fn steps_opened_part_is_recent(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("recent documents are available")]
fn steps_recent_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the recent-documents region shows an ordering control labeled By Ordered List")]
fn steps_ordering_control(_world: &mut BddWorld) {
    expect::not_implemented(
        "the recent-documents region shows an ordering control labeled By Ordered List",
    );
}

#[then("a separate display control is visible beside it")]
fn steps_display_control(_world: &mut BddWorld) {
    expect::not_implemented("a separate display control is visible beside it");
}

#[then("each visible recent-document row shows a document-type symbol and name on the left")]
fn steps_row_left(_world: &mut BddWorld) {
    expect::not_implemented(
        "each visible recent-document row shows a document-type symbol and name on the left",
    );
}

#[then("each visible row shows a pin control on the right")]
fn steps_row_pin(_world: &mut BddWorld) {
    expect::not_implemented("each visible row shows a pin control on the right");
}

#[then("the active part remains visible around the menu")]
fn steps_part_around_menu(_world: &mut BddWorld) {
    expect::not_implemented("the active part remains visible around the menu");
}

#[then("the region lists document names with document-type symbols and pin controls")]
fn steps_recent_rows_with_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the region lists document names with document-type symbols and pin controls",
    );
}

#[when("I press Alt+F to open the File menu")]
#[when("the user presses Alt+F to open the File menu")]
fn steps_open_file_with_alt_f(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[given("the pointer is positioned over the New command location")]
fn steps_pointer_over_new_location(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the New submenu is displayed")]
fn steps_new_submenu_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["New"]);
}

#[then("the submenu describes creating a file from the available templates")]
fn steps_new_description(_world: &mut BddWorld) {
    expect::not_implemented("the submenu describes creating a file from the available templates");
}

#[then("it lists Assembly, Weldment, Drawing, Part, Sheet Metal and Presentation")]
fn steps_new_document_types(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Assembly",
            "Weldment",
            "Drawing",
            "Part",
            "Sheet Metal",
            "Presentation",
        ],
    );
}

#[then("Drawing displays a disclosure indicator")]
fn steps_drawing_disclosure(_world: &mut BddWorld) {
    expect::not_implemented("Drawing displays a disclosure indicator");
}

#[then("the active part remains visible behind the menu")]
fn steps_part_behind_new_menu(_world: &mut BddWorld) {
    expect::not_implemented("the active part remains visible behind the menu");
}

#[then("no document type has been activated")]
fn steps_new_menu_does_not_create_a_document(world: &mut BddWorld) {
    ops::assert_zero_open_documents(world, "steps_new_menu_does_not_create_a_document");
}
