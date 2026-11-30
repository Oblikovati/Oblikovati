// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/drawing/sheets/sheets.feature` (browser, creation, navigation, copy/paste).
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    SHEET_PORTRAIT, SHEET_SIZE_A4, SHEET_SIZE_CUSTOM, TOP_LEFT_TITLE_BLOCK,
};
use oblikovati_viewport::ViewportPhysicalKey;

mod edit_steps;
pub(super) mod helpers;
use helpers::*;

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its first sheet")]
fn given_blank_drawing_first_sheet(world: &mut ApplicationWorld) {
    let path = copy_fixture(world, "fixtures/cad/blank-drawing.odd");
    let id = oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("open blank drawing")
        .id;
    world.other_document = Some(id);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet(), 0);
}

#[given("that native sheet specifies a border and the Default title block")]
fn given_native_sheet_border_and_title_block(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[0];
    assert!(sheet.border, "expected sheet border");
    assert_eq!(sheet.title_block, "Default");
}

#[given("the drawing has one sheet")]
fn given_drawing_has_one_sheet(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 1);
}

#[when("I open the sheet's browser context menu")]
fn when_open_sheet_context_menu(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let idx = doc.active_sheet();
    open_sheet_context_menu(world, idx);
}

#[then("the menu offers Edit Sheet, Base View and Create Sheet Format")]
fn then_menu_offers_sheet_commands(world: &mut ApplicationWorld) {
    for item in ["Edit Sheet", "Base View", "Create Sheet Format"] {
        world.expect_text(item);
        assert!(world.run_is_enabled(item), "expected {item:?} enabled");
    }
}

#[then("Previous Sheet and Next Sheet are disabled")]
fn then_prev_next_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Previous Sheet");
    world.expect_text("Next Sheet");
    assert!(
        !world.run_is_enabled("Previous Sheet"),
        "expected Previous Sheet disabled"
    );
    assert!(
        !world.run_is_enabled("Next Sheet"),
        "expected Next Sheet disabled"
    );
}

#[then("the drawing browser contains the sheet's border and title block")]
fn then_browser_contains_border_and_title_block(world: &mut ApplicationWorld) {
    let browser_text = compact(&world.window_text("Model"));
    assert!(
        browser_text.contains(&compact("Default Border")),
        "expected Default Border in browser, got {browser_text:?}"
    );
    assert!(
        browser_text.contains(&compact("Title Block")),
        "expected Title Block in browser, got {browser_text:?}"
    );
}

#[given("the user sets the first sheet to A4 portrait through Edit Sheet and confirms the change")]
fn given_user_sets_first_sheet_a4_portrait(world: &mut ApplicationWorld) {
    configure_first_sheet_a4_portrait(world);
}

#[given("the drawing has one A4 portrait sheet")]
fn given_one_a4_portrait_sheet(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 1);
    assert_eq!(doc.sheets()[0].size, SHEET_SIZE_A4);
    assert_eq!(doc.sheets()[0].orientation, SHEET_PORTRAIT);
}

#[when("I choose New Sheet")]
fn when_choose_new_sheet(world: &mut ApplicationWorld) {
    click_new_sheet_ribbon(world);
}

#[then("a second sheet is added to the drawing browser and becomes active")]
fn then_second_sheet_added_and_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 2);
    assert_eq!(doc.active_sheet(), 1);
    let label = doc.sheet_browser_label(1);
    let browser_text = world.window_text("Model");
    assert!(
        browser_text.contains(&label),
        "expected {label:?} in browser, got {browser_text:?}"
    );
}

#[then("the new sheet is A4 portrait with a border and title block")]
fn then_new_sheet_is_a4_portrait(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.size, SHEET_SIZE_A4);
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
    assert!(sheet.border);
    assert_eq!(sheet.title_block, "Default");
}

#[then("the title block shows sheet 2 of 2")]
fn then_title_block_shows_2_of_2(world: &mut ApplicationWorld) {
    world.expect_text("Sheet 2 of 2");
}

#[when("I double-click the first sheet in the browser")]
fn when_double_click_first_sheet(world: &mut ApplicationWorld) {
    let center = sheet_browser_row_center(world, 0);
    double_click_point(world, center);
}

#[then("the first sheet becomes active")]
fn then_first_sheet_becomes_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet(), 0);
}

#[then("its title block shows sheet 1 of 2")]
fn then_title_block_shows_1_of_2(world: &mut ApplicationWorld) {
    world.expect_text("Sheet 1 of 2");
}

#[given("the user creates a second sheet and activates the first sheet")]
fn given_create_second_and_activate_first(world: &mut ApplicationWorld) {
    click_new_sheet_ribbon(world);
    let center = sheet_browser_row_center(world, 0);
    double_click_point(world, center);
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 2);
    assert_eq!(doc.active_sheet(), 0);
}

#[given("the drawing has two counted sheets with numbered title blocks")]
fn given_two_counted_sheets(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 2);
    assert_eq!(doc.counted_sheet_total(), 2);
}

#[given("the first sheet is active")]
fn given_first_sheet_is_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet(), 0);
}

#[given("the drawing has two sheets and the first sheet is active")]
fn given_two_sheets_first_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 2);
    assert_eq!(doc.active_sheet(), 0);
}

#[when("I press Control and Page Down")]
fn when_ctrl_page_down(world: &mut ApplicationWorld) {
    send_ctrl_key(world, ViewportPhysicalKey::PageDown);
}

#[then("the second sheet becomes active")]
fn then_second_sheet_becomes_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet(), 1);
}

#[when("I press Control and Page Up")]
fn when_ctrl_page_up(world: &mut ApplicationWorld) {
    send_ctrl_key(world, ViewportPhysicalKey::PageUp);
}

#[given("the user creates a second sheet and leaves it counted")]
fn given_create_second_counted(world: &mut ApplicationWorld) {
    click_new_sheet_ribbon(world);
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 2);
    assert!(!doc.sheets()[1].exclude_from_count);
}

#[given("the first sheet is excluded from the sheet count")]
fn given_first_sheet_excluded(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(doc.sheets()[0].exclude_from_count);
}

#[given("it has a custom portrait format and a title block at the top")]
fn given_first_sheet_custom_portrait_top_tb(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[0];
    assert_eq!(sheet.size, SHEET_SIZE_CUSTOM);
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
    assert_eq!(sheet.title_block_at, TOP_LEFT_TITLE_BLOCK);
}

#[given("another counted sheet exists")]
fn given_another_counted_sheet_exists(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(doc.sheets().len() >= 2);
    assert!(!doc.sheets()[1].exclude_from_count);
}

#[when("I copy the first sheet from its browser context menu")]
fn when_copy_first_sheet(world: &mut ApplicationWorld) {
    open_sheet_context_menu(world, 0);
    click_text_wayland(world, "Copy");
    world.pump(Vec::new());
}

#[when("I paste on the drawing browser root")]
fn when_paste_on_drawing_root(world: &mut ApplicationWorld) {
    let root = drawing_root_row_center(world);
    right_click_point(world, root);
    world.expect_text("Paste");
    click_text_wayland(world, "Paste");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a new sheet named Copy of Sheet appears in the browser")]
fn then_copy_of_sheet_appears(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(
        doc.sheets().iter().any(|s| s.name == "Copy of Sheet"),
        "expected Copy of Sheet in drawing sheets"
    );
    let browser_text = compact(&world.window_text("Model"));
    assert!(
        browser_text.contains(&compact("Copy of Sheet")),
        "expected Copy of Sheet in browser, got {browser_text:?}"
    );
}

#[then("the previously active sheet remains displayed")]
fn then_previously_active_remains(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet(), 1);
}

#[when("I activate the copied sheet")]
fn when_activate_copied_sheet(world: &mut ApplicationWorld) {
    let copied_idx = {
        let (_, doc) = active_drawing(world);
        doc.sheets()
            .iter()
            .position(|s| s.name == "Copy of Sheet")
            .expect("Copy of Sheet index")
    };
    open_sheet_context_menu(world, copied_idx);
    click_text_wayland(world, "Activate");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.active_sheet(), copied_idx);
}

#[then("it has the custom portrait format, border and top title block")]
fn then_copied_sheet_format_border_top_tb(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.size, SHEET_SIZE_CUSTOM);
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
    assert!(sheet.border);
    assert_eq!(sheet.title_block_at, TOP_LEFT_TITLE_BLOCK);
}
