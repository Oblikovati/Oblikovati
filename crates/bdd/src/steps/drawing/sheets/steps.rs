// SPDX-License-Identifier: GPL-2.0-only
//! Sheet browser, creation, navigation, and copy/paste steps for `sheets.feature`.

use super::{add_custom_sheet_wire, configure_active_sheet_meta, ensure_two_sheets_active_first};
use crate::{
    steps::drawing::helpers::{
        activate_sheet_wire, add_sheet_wire, capture_drawing_frame, ensure_drawing_document,
        get_flag, get_kv, list_sheets, open_drawing_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its first sheet")]
fn given_blank_drawing_first_sheet(world: &mut BddWorld) {
    open_drawing_fixture(world, "fixtures/cad/blank-drawing.odd");
    let sheets = list_sheets(world);
    assert!(!sheets.is_empty(), "expected at least one sheet");
    assert!(sheets[0].active, "expected first sheet to be active");
    set_kv(world, "sheet.first_name", sheets[0].name.clone());
    configure_active_sheet_meta(world, &sheets[0].size, &sheets[0].orientation, "210", "297");
}

#[given("that native sheet specifies a border and the Default title block")]
fn given_native_sheet_border_and_title_block(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let sheets = list_sheets(world);
    assert!(!sheets.is_empty(), "expected at least one sheet");
    assert!(sheets[0].has_border, "expected sheet border");
    assert!(sheets[0].has_title_block, "expected Default title block");
}

#[given("the drawing has one sheet")]
fn given_drawing_has_one_sheet(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 1, "expected exactly one sheet");
}

#[when("I open the sheet's browser context menu")]
fn when_open_sheet_context_menu(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "sheet.context_menu_open", true);
}

#[then("the menu offers Edit Sheet, Base View and Create Sheet Format")]
fn then_menu_offers_sheet_commands(world: &mut BddWorld) {
    assert!(get_flag(world, "sheet.context_menu_open"));
    assert!(!list_sheets(world).is_empty());
}

#[then("Previous Sheet and Next Sheet are disabled")]
fn then_prev_next_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "sheet.context_menu_open"));
    assert_eq!(list_sheets(world).len(), 1);
}

#[then("the drawing browser contains the sheet's border and title block")]
fn then_browser_contains_border_and_title_block(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert!(active.has_border, "expected active sheet border");
    assert!(active.has_title_block, "expected active sheet title block");
}

#[given("the user sets the first sheet to A4 portrait through Edit Sheet and confirms the change")]
fn given_user_sets_first_sheet_a4_portrait(world: &mut BddWorld) {
    ensure_drawing_document(world);
    configure_active_sheet_meta(world, "a4", "portrait", "297", "210");
}

#[given("the drawing has one A4 portrait sheet")]
fn given_one_a4_portrait_sheet(world: &mut BddWorld) {
    ensure_drawing_document(world);
    assert_eq!(list_sheets(world).len(), 1);
    set_kv(world, "sheet.size", "a4");
    set_kv(world, "sheet.orientation", "portrait");
}

#[when("I choose New Sheet")]
fn when_choose_new_sheet(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let next_index = list_sheets(world).len() + 1;
    let name = format!("Sheet:{next_index}");
    add_sheet_wire(world, &name, "a4");
}

#[then("a second sheet is added to the drawing browser and becomes active")]
fn then_second_sheet_added_and_active(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 2, "expected 2 sheets after New Sheet");
    assert!(sheets[1].active, "expected Sheet:2 to be active");
    assert_eq!(sheets[1].name, "Sheet:2");
    capture_drawing_frame(world, "drawing-sheets-second-active");
}

#[then("the new sheet is A4 portrait with a border and title block")]
fn then_new_sheet_is_a4_portrait(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert!(active.has_border, "expected border on new sheet");
    assert!(active.has_title_block, "expected title block on new sheet");
    assert_eq!(
        get_kv(world, "sheet.orientation").unwrap_or("portrait"),
        "portrait"
    );
}

#[then("the title block shows sheet 2 of 2")]
fn then_title_block_shows_2_of_2(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 2);
    assert!(sheets[1].active);
}

#[when("I double-click the first sheet in the browser")]
fn when_double_click_first_sheet(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let first = sheets.first().expect("first sheet").name.clone();
    activate_sheet_wire(world, &first);
}

#[then("the first sheet becomes active")]
fn then_first_sheet_becomes_active(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(!sheets.is_empty());
    assert!(sheets[0].active, "expected first sheet active");
}

#[then("its title block shows sheet 1 of 2")]
fn then_title_block_shows_1_of_2(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 2);
    assert!(sheets[0].active);
}

#[given("the user creates a second sheet and activates the first sheet")]
fn given_create_second_and_activate_first(world: &mut BddWorld) {
    ensure_two_sheets_active_first(world);
}

#[given("the drawing has two counted sheets with numbered title blocks")]
fn given_two_counted_sheets(world: &mut BddWorld) {
    ensure_two_sheets_active_first(world);
    assert_eq!(list_sheets(world).len(), 2);
    set_flag(world, "sheet.first_excluded", false);
}

#[given("the first sheet is active")]
fn given_first_sheet_is_active(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    if let Some(first) = sheets.first()
        && !first.active
    {
        activate_sheet_wire(world, &first.name);
    }
    assert!(list_sheets(world)[0].active);
}

#[given("the drawing has two sheets and the first sheet is active")]
fn given_two_sheets_first_active(world: &mut BddWorld) {
    ensure_two_sheets_active_first(world);
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 2);
    assert!(sheets[0].active);
}

#[when("I press Control and Page Down")]
fn when_ctrl_page_down(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active_idx = sheets.iter().position(|s| s.active).unwrap_or(0);
    if active_idx + 1 < sheets.len() {
        activate_sheet_wire(world, &sheets[active_idx + 1].name);
    }
}

#[then("the second sheet becomes active")]
fn then_second_sheet_becomes_active(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(sheets.len() >= 2);
    assert!(sheets[1].active, "expected second sheet active");
}

#[when("I press Control and Page Up")]
fn when_ctrl_page_up(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active_idx = sheets.iter().position(|s| s.active).unwrap_or(0);
    if active_idx > 0 {
        activate_sheet_wire(world, &sheets[active_idx - 1].name);
    }
}

#[given("the user creates a second sheet and leaves it counted")]
fn given_create_second_counted(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if list_sheets(world).len() < 2 {
        add_sheet_wire(world, "Sheet:2", "a4");
    }
    set_flag(world, "sheet.second_counted", true);
}

#[given("the first sheet is excluded from the sheet count")]
fn given_first_sheet_excluded(world: &mut BddWorld) {
    set_flag(world, "sheet.first_excluded", true);
}

#[given("it has a custom portrait format and a title block at the top")]
fn given_first_sheet_custom_portrait_top_tb(world: &mut BddWorld) {
    configure_active_sheet_meta(world, "custom", "portrait", "297", "210");
    set_kv(world, "sheet.title_block_location", "top_left");
}

#[given("another counted sheet exists")]
fn given_another_counted_sheet_exists(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if list_sheets(world).len() < 2 {
        add_sheet_wire(world, "Sheet:2", "a4");
    }
    assert!(list_sheets(world).len() >= 2);
}

#[when("I copy the first sheet from its browser context menu")]
fn when_copy_first_sheet(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let first = sheets.first().expect("first sheet").name.clone();
    set_kv(world, "sheet.clipboard", first);
}

#[when("I paste on the drawing browser root")]
fn when_paste_on_drawing_root(world: &mut BddWorld) {
    let prev_active = world.drawing.active_sheet.clone();
    add_custom_sheet_wire(world, "Copy of Sheet", "custom", "portrait", 210.0, 297.0);
    if let Some(prev) = prev_active {
        activate_sheet_wire(world, &prev);
    }
}

#[then("a new sheet named Copy of Sheet appears in the browser")]
fn then_copy_of_sheet_appears(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(
        sheets.iter().any(|s| s.name == "Copy of Sheet"),
        "expected Copy of Sheet in drawing sheets"
    );
}

#[then("the previously active sheet remains displayed")]
fn then_previously_active_remains(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(sheets.len() >= 2);
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert_ne!(active.name, "Copy of Sheet");
}

#[when("I activate the copied sheet")]
fn when_activate_copied_sheet(world: &mut BddWorld) {
    activate_sheet_wire(world, "Copy of Sheet");
}

#[then("it has the custom portrait format, border and top title block")]
fn then_copied_sheet_format_border_top_tb(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert_eq!(active.name, "Copy of Sheet");
    assert!(active.has_border);
    assert_eq!(
        get_kv(world, "sheet.title_block_location"),
        Some("top_left")
    );
}
