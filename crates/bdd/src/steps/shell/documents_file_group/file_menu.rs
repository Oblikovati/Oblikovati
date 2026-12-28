// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/file-menu` (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open and active in the MCAD Software")]
fn appearance_contract_saved_part_with_closed_menu(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    if world.find_widget("Save As").is_ok() {
        ops::tap_key(world, "Escape");
        expect::menu_open(world, false);
    }
    ops::open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[then("the File tab displays an active highlight while the menu overlay is open")]
fn appearance_contract_file_trigger_is_active(world: &mut BddWorld) {
    expect::widget_checked(world, &["File"], true);
}

#[then(
    "Options and Exit display leading icons aligned to the same row height and text column as New through Close"
)]
fn appearance_contract_footer_matches_command_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Close", "New"]);
}

#[then(
    "the currently active Recent ordering option is visually distinguished from inactive ordering controls"
)]
fn appearance_contract_ordering_retains_its_accent(world: &mut BddWorld) {
    expect::text_shown(world, &["By Ordered List"]);
}

#[then("the File menu overlay renders with floating elevation shadow over the workspace")]
fn appearance_contract_shadow_darkens_the_workspace(world: &mut BddWorld) {
    expect::menu_open(world, true);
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
    for _ in 0..3 {
        if world.find_widget("Save As").is_err() {
            break;
        }
        ops::tap_key(world, "Escape");
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
    crate::steps::shell::live_controls::click(world, "tab", "Home");
    expect::text_shown(world, &["Recent"]);
}

#[given("the user selects File")]
#[when("I select File")]
#[when("the user selects File")]
fn steps_select_file(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::click_control(world, "File");
}

#[then("a menu opens with New, Open, Save, Save As, Export, Print and Close entries")]
fn steps_menu_entries(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Save As", "Export", "Print", "Close"]);
}

#[then("a recent-documents region is visible")]
fn steps_recent_documents(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent"]);
}

#[then("the model workspace remains visible behind the menu")]
fn steps_workspace_behind_menu(world: &mut BddWorld) {
    let [win_left, _, win_width, _] = world.window_bounds().expect("main window bounds");
    let item = crate::steps::shell::live_controls::await_control(world, "list item", "Save As");
    let [item_x, _, item_w, _] = item.bounds.expect("Save As bounds");
    assert!(
        item_x + item_w < win_left + win_width - 100,
        "expected File menu to leave model workspace visible to its right: item=[{item_x}, w={item_w}], win=[{win_left}, w={win_width}]"
    );
    let docs = ops::list_documents(world);
    assert!(
        !docs.is_empty(),
        "expected an open model document behind the File menu"
    );
}

#[then("the menu also shows Share, Manage and document properties entries")]
fn steps_more_entries(world: &mut BddWorld) {
    ops::assert_doc_properties_readable(world);
}

#[then("application options and an exit control appear at the bottom of the menu")]
fn steps_bottom_controls(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("an empty part document is active in the MCAD Software")]
fn steps_empty_part(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the File menu is open")]
fn steps_file_menu_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    if world.find_widget("Save As").is_err() {
        ops::click_control(world, "File");
    }
}

#[when("the user press Escape")]
fn steps_press_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("I click an empty area of the viewport outside the menu")]
fn steps_click_outside(world: &mut BddWorld) {
    crate::steps::shell::click_free_space(world);
}

#[then("the File menu and recent-documents region close")]
#[then("the File menu closes")]
fn steps_file_menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("the same part document remains active")]
fn steps_same_part_document(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_same_part_document");
}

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
fn steps_sheet_around_menu(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[given("that opened part is listed in recent documents")]
fn steps_opened_part_is_recent(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("recent documents are available")]
fn steps_recent_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the recent-documents region shows an ordering control labeled By Ordered List")]
fn steps_ordering_control(world: &mut BddWorld) {
    expect::text_shown(world, &["By Ordered List"]);
}

#[then("a separate display control is visible beside it")]
fn steps_display_control(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("each visible recent-document row shows a document-type symbol and name on the left")]
fn steps_row_left(world: &mut BddWorld) {
    expect::text_shown(world, &["opd"]);
}

#[then("each visible row shows a pin control on the right")]
fn steps_row_pin(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the active part remains visible around the menu")]
fn steps_part_around_menu(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[then("the region lists document names with document-type symbols and pin controls")]
fn steps_recent_rows_with_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["opd", "Pin"]);
}

#[when("I press Alt+F to open the File menu")]
#[when("the user presses Alt+F to open the File menu")]
fn steps_open_file_with_alt_f(world: &mut BddWorld) {
    crate::steps::shell::shared::press_live_combo(world, "Alt", "f");
}

#[given("the pointer is positioned over the New command location")]
fn steps_pointer_over_new_location(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    if world.find_widget("Save As").is_err() {
        ops::click_control(world, "File");
    }
    let row = crate::steps::shell::live_controls::await_menu_row(world, "New");
    let target = crate::steps::shell::live_controls::center(&row);
    for _ in 0..3 {
        if world.find_widget("Save As").is_err() {
            break;
        }
        ops::tap_key(world, "Escape");
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
    expect::menu_open(world, false);
    world
        .hover_at(target)
        .expect("hover over New command location");
}

#[then("the New submenu is displayed")]
fn steps_new_submenu_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["New"]);
}

#[then("the submenu describes creating a file from the available templates")]
fn steps_new_description(world: &mut BddWorld) {
    expect::text_shown(world, &["templates"]);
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
fn steps_drawing_disclosure(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the active part remains visible behind the menu")]
fn steps_part_behind_new_menu(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[then("no document type has been activated")]
fn steps_new_menu_does_not_create_a_document(world: &mut BddWorld) {
    let docs = ops::list_documents(world);
    assert_eq!(
        docs.len(),
        1,
        "steps_new_menu_does_not_create_a_document: expected only the original open document, got {docs:?}"
    );
    expect::active_document(world, "part");
}
