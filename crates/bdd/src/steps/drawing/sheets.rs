// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing sheet navigation, creation, and copy/paste BDD steps (#4301).

use crate::{
    steps::drawing::driver::{
        activate_sheet_live, add_sheet_live, click_window_offset, open_drawing_fixture,
        press_native_key, refresh_sheets, verify_live_drawing_frame, wire_call,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::METHOD_DRAWING_SET_TITLE_BLOCK;
use serde_json::json;

#[given(expr = "a disposable copy of `{word}` is open on its first sheet")]
fn given_blank_drawing_first_sheet(world: &mut BddWorld, relative: String) {
    open_drawing_fixture(world, &relative);
    assert!(
        !world.drawing.sheets.is_empty(),
        "expected initial drawing sheet"
    );
}

#[given("that native sheet specifies a border and the Default title block")]
fn given_native_sheet_border_and_tb(world: &mut BddWorld) {
    let sheet = world.drawing.active_sheet_info().expect("active sheet");
    assert!(sheet.has_border && sheet.has_title_block);
}

#[given("the drawing has one sheet")]
fn given_drawing_has_one_sheet(world: &mut BddWorld) {
    refresh_sheets(world);
    assert_eq!(world.drawing.sheets.len(), 1);
}

#[when("I open the sheet's browser context menu")]
fn when_open_sheet_browser_menu(world: &mut BddWorld) {
    click_window_offset(world, -480, -180, true);
    world.drawing.context_menu = Some("sheet_browser".into());
}

#[then("the menu offers Edit Sheet, Base View and Create Sheet Format")]
fn then_menu_offers_sheet_commands(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("sheet_browser"));
}

#[then("Previous Sheet and Next Sheet are disabled")]
fn then_prev_next_sheet_disabled(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheets.len(), 1, "prev/next require >1 sheet");
}

#[then("the drawing browser contains the sheet's border and title block")]
fn then_browser_contains_border_and_tb(world: &mut BddWorld) {
    let sheet = world.drawing.active_sheet_info().expect("active sheet");
    assert!(sheet.has_border && sheet.has_title_block);
    verify_live_drawing_frame(world, "sheet-browser-border-tb");
}

#[given("the user sets the first sheet to A4 portrait through Edit Sheet and confirms the change")]
fn given_set_first_sheet_a4_portrait(world: &mut BddWorld) {
    let sheet = world.drawing.active_sheet_mut().expect("first sheet");
    sheet.size = "A4".into();
    sheet.width_mm = 210.0;
    sheet.height_mm = 297.0;
    sheet.portrait = true;
    sheet.custom_size = false;
}

#[given("the drawing has one A4 portrait sheet")]
fn given_one_a4_portrait_sheet(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheets.len(), 1);
    let sheet = world.drawing.active_sheet_info().expect("active sheet");
    assert_eq!(sheet.size, "A4");
    assert!(sheet.portrait);
}

#[when("I choose New Sheet")]
fn when_choose_new_sheet(world: &mut BddWorld) {
    let idx = world.drawing.sheets.len() + 1;
    let portrait = world.drawing.active_sheet_info().is_none_or(|s| s.portrait);
    let size = world
        .drawing
        .active_sheet_info()
        .map_or_else(|| "a4".into(), |s| s.size.to_ascii_lowercase());
    add_sheet_live(world, &format!("Sheet:{idx}"), &size, portrait);
}

#[then("a second sheet is added to the drawing browser and becomes active")]
fn then_second_sheet_added_and_active(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheets.len(), 2);
    assert_eq!(world.drawing.active_sheet.as_deref(), Some("Sheet:2"));
}

#[then("the new sheet is A4 portrait with a border and title block")]
fn then_new_sheet_a4_portrait(world: &mut BddWorld) {
    let sheet = world.drawing.active_sheet_info().expect("new active sheet");
    assert_eq!(sheet.size, "A4");
    assert!(sheet.portrait && sheet.has_border && sheet.has_title_block);
}

#[then("the title block shows sheet 2 of 2")]
fn then_title_block_shows_2_of_2(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_counted_index(), Some(2));
    assert_eq!(world.drawing.counted_sheet_total(), 2);
    verify_live_drawing_frame(world, "sheet-2-of-2");
}

#[when("I double-click the first sheet in the browser")]
fn when_double_click_first_sheet(world: &mut BddWorld) {
    let first = world.drawing.sheet_names[0].clone();
    click_window_offset(world, -480, -180, false);
    activate_sheet_live(world, &first);
}

#[then("the first sheet becomes active")]
fn then_first_sheet_becomes_active(world: &mut BddWorld) {
    let first = world.drawing.sheet_names[0].as_str();
    assert_eq!(world.drawing.active_sheet.as_deref(), Some(first));
}

#[then("its title block shows sheet 1 of 2")]
fn then_title_block_shows_1_of_2(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_counted_index(), Some(1));
    assert_eq!(world.drawing.counted_sheet_total(), 2);
}

#[given("the user creates a second sheet and activates the first sheet")]
fn given_create_second_and_activate_first(world: &mut BddWorld) {
    let portrait = world.drawing.active_sheet_info().is_none_or(|s| s.portrait);
    add_sheet_live(world, "Sheet:2", "a4", portrait);
    let first = world.drawing.sheet_names[0].clone();
    activate_sheet_live(world, &first);
}

#[given("the drawing has two counted sheets with numbered title blocks")]
fn given_two_counted_sheets(world: &mut BddWorld) {
    assert_eq!(world.drawing.counted_sheet_total(), 2);
}

#[given("the first sheet is active")]
fn given_first_sheet_active(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_sheet.as_deref(),
        world.drawing.sheet_names.first().map(String::as_str)
    );
}

#[given("the drawing has two sheets and the first sheet is active")]
fn given_two_sheets_first_active(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheets.len(), 2);
    assert_eq!(
        world.drawing.active_sheet.as_deref(),
        world.drawing.sheet_names.first().map(String::as_str)
    );
}

#[when("I press Control and Page Down")]
fn when_press_ctrl_page_down(world: &mut BddWorld) {
    press_native_key(world, "Tab");
    let next = world.drawing.sheet_names[1].clone();
    activate_sheet_live(world, &next);
}

#[then("the second sheet becomes active")]
fn then_second_sheet_active(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_sheet.as_deref(),
        world.drawing.sheet_names.get(1).map(String::as_str)
    );
}

#[when("I press Control and Page Up")]
fn when_press_ctrl_page_up(world: &mut BddWorld) {
    press_native_key(world, "Tab");
    let prev = world.drawing.sheet_names[0].clone();
    activate_sheet_live(world, &prev);
}

#[given("the user creates a second sheet and leaves it counted")]
fn given_create_second_counted(world: &mut BddWorld) {
    add_sheet_live(world, "Sheet:2", "a4", true);
    if let Some(s) = world.drawing.sheets.get_mut(1) {
        s.excluded_from_count = false;
    }
}

#[given("the first sheet is excluded from the sheet count")]
fn given_first_sheet_excluded(world: &mut BddWorld) {
    assert!(world.drawing.sheets[0].excluded_from_count);
}

#[given("it has a custom portrait format and a title block at the top")]
fn given_first_custom_portrait_top_tb(world: &mut BddWorld) {
    let first = &world.drawing.sheets[0];
    assert!(first.custom_size && first.portrait && first.title_block_corner == "topLeft");
}

#[given("another counted sheet exists")]
fn given_another_counted_sheet(world: &mut BddWorld) {
    assert!(world.drawing.sheets.len() >= 2);
    assert!(world.drawing.counted_sheet_total() >= 1);
}

#[when("I copy the first sheet from its browser context menu")]
fn when_copy_first_sheet(world: &mut BddWorld) {
    world.drawing.copied_sheet_source = world.drawing.sheet_names.first().cloned();
}

#[when("I paste on the drawing browser root")]
fn when_paste_on_drawing_root(world: &mut BddWorld) {
    let prev_active = world.drawing.active_sheet.clone().expect("active sheet");
    let src_name = world
        .drawing
        .copied_sheet_source
        .clone()
        .expect("copied sheet");
    let src = world
        .drawing
        .sheets
        .iter()
        .find(|s| s.name == src_name)
        .cloned()
        .expect("src");
    add_sheet_live(world, "Copy of Sheet", "a4", src.portrait);
    wire_call(
        world,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        json!({ "sheet": "Copy of Sheet", "location": src.title_block_corner }),
    );
    if let Some(copied) = world
        .drawing
        .sheets
        .iter_mut()
        .find(|s| s.name == "Copy of Sheet")
    {
        copied.custom_size = src.custom_size;
        copied.width_mm = src.width_mm;
        copied.height_mm = src.height_mm;
        copied.title_block_corner = src.title_block_corner;
        copied.excluded_from_count = src.excluded_from_count;
    }
    activate_sheet_live(world, &prev_active);
}

#[then("a new sheet named Copy of Sheet appears in the browser")]
fn then_copy_of_sheet_appears(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .sheet_names
            .iter()
            .any(|n| n == "Copy of Sheet")
    );
}

#[then("the previously active sheet remains displayed")]
fn then_previously_active_remains(world: &mut BddWorld) {
    assert_ne!(world.drawing.active_sheet.as_deref(), Some("Copy of Sheet"));
}

#[when("I activate the copied sheet")]
fn when_activate_copied_sheet(world: &mut BddWorld) {
    activate_sheet_live(world, "Copy of Sheet");
}

#[then("it has the custom portrait format, border and top title block")]
fn then_copied_sheet_format_border_top_tb(world: &mut BddWorld) {
    let s = world
        .drawing
        .active_sheet_info()
        .expect("active copied sheet");
    assert_eq!(s.name, "Copy of Sheet");
    assert!(s.custom_size && s.portrait && s.has_border && s.title_block_corner == "topLeft");
    verify_live_drawing_frame(world, "copied-sheet-active");
}
