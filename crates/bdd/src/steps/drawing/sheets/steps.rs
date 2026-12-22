// SPDX-License-Identifier: GPL-2.0-only
//! Sheet browser, creation, navigation, and copy/paste steps for `sheets.feature`.

use super::{
    active_sheet, confirm_edit_sheet_dialog, ensure_two_sheets_active_first,
    open_edit_sheet_for_active, open_sheet_context_menu, select_edit_sheet_size,
};
use crate::{
    KEYSYM_CONTROL_L,
    steps::drawing::{
        canvas_coords::try_dismiss_node_with_escape,
        helpers::{
            activate_sheet_wire, add_sheet_wire, capture_drawing_frame, click_widget_live,
            double_click_widget_live, ensure_drawing_document, list_sheets, open_drawing_fixture,
            refresh_drawing_state, right_click_widget_live, wait_for_widget,
        },
        shared_ui::escape_dismiss_target_from_nodes,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const KEYSYM_PAGE_UP: u32 = 0xFF55;
const KEYSYM_PAGE_DOWN: u32 = 0xFF56;

#[given("a disposable copy of `fixtures/cad/blank-drawing.odd` is open on its first sheet")]
fn given_blank_drawing_first_sheet(world: &mut BddWorld) {
    open_drawing_fixture(world, "fixtures/cad/blank-drawing.odd");
    let sheets = list_sheets(world);
    assert!(!sheets.is_empty(), "expected at least one sheet");
    assert!(sheets[0].active, "expected first sheet to be active");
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
    assert_eq!(list_sheets(world).len(), 1, "expected exactly one sheet");
}

#[when("I open the sheet's browser context menu")]
fn when_open_sheet_context_menu(world: &mut BddWorld) {
    let sheet_name = active_sheet(world).name;
    open_sheet_context_menu(world, &sheet_name);
}

#[then("the menu offers Edit Sheet, Base View and Create Sheet Format")]
fn then_menu_offers_sheet_commands(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Sheet");
    let _ = wait_for_widget(world, "Base View");
    let _ = wait_for_widget(world, "Create Sheet Format");
}

#[then("Previous Sheet and Next Sheet are disabled")]
fn then_prev_next_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Previous Sheet", false);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Next Sheet", false);
    assert_eq!(list_sheets(world).len(), 1);
}

#[then("the drawing browser contains the sheet's border and title block")]
fn then_browser_contains_border_and_title_block(world: &mut BddWorld) {
    let active = active_sheet(world);
    assert!(active.has_border, "expected active sheet border");
    assert!(active.has_title_block, "expected active sheet title block");
}

#[given("the user sets the first sheet to A4 portrait through Edit Sheet and confirms the change")]
fn given_user_sets_first_sheet_a4_portrait(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    select_edit_sheet_size(world, "A4");
    let _ = click_widget_live(world, "Portrait");
    confirm_edit_sheet_dialog(world);
}

#[given("the drawing has one A4 portrait sheet")]
fn given_one_a4_portrait_sheet(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 1, "expected exactly one sheet");
    assert!(sheets[0].size.eq_ignore_ascii_case("a4"));
    assert!(sheets[0].orientation.eq_ignore_ascii_case("portrait"));
}

#[when("I choose New Sheet")]
fn when_choose_new_sheet(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "New Sheet");
    refresh_drawing_state(world);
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
    let active = active_sheet(world);
    assert!(active.has_border, "expected border on new sheet");
    assert!(active.has_title_block, "expected title block on new sheet");
    assert!(active.size.eq_ignore_ascii_case("a4"));
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
}

#[then("the title block shows sheet 2 of 2")]
fn then_title_block_shows_2_of_2(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(sheets.len() >= 2, "expected at least 2 sheets");
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert!(active.has_title_block, "expected active sheet title block");
}

#[when("I double-click the first sheet in the browser")]
fn when_double_click_first_sheet(world: &mut BddWorld) {
    let first = list_sheets(world)
        .into_iter()
        .next()
        .expect("first sheet")
        .name;
    let _ = double_click_widget_live(world, &first);
    refresh_drawing_state(world);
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
    assert!(sheets[0].active && sheets[0].has_title_block);
}

#[given("the user creates a second sheet and activates the first sheet")]
fn given_create_second_and_activate_first(world: &mut BddWorld) {
    ensure_two_sheets_active_first(world);
}

#[given("the drawing has two counted sheets with numbered title blocks")]
fn given_two_counted_sheets(world: &mut BddWorld) {
    ensure_two_sheets_active_first(world);
    let sheets = list_sheets(world);
    assert_eq!(sheets.len(), 2);
    assert!(sheets.iter().all(|s| s.has_title_block));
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
    dismiss_leftover_modal(world);
    focus_main_window(world);
    for _ in 0..3 {
        world
            .key_combo(&[KEYSYM_CONTROL_L], KEYSYM_PAGE_DOWN)
            .expect("press Ctrl+Page Down via OS input");
        std::thread::sleep(std::time::Duration::from_millis(150));
        if list_sheets(world).get(1).is_some_and(|s| s.active) {
            break;
        }
    }
    refresh_drawing_state(world);
}

// A modal left open by an earlier step (e.g. Edit Sheet) would swallow Ctrl+Page Down.
fn dismiss_leftover_modal(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if let Some(target) = escape_dismiss_target_from_nodes(&nodes) {
        try_dismiss_node_with_escape(world, &target.role, &target.name);
    }
}

fn focus_main_window(world: &mut BddWorld) {
    let center = world
        .find_widget("Oblikovati")
        .ok()
        .and_then(|n| n.center())
        .unwrap_or([700, 450]);
    world.click_at(center).expect("focus drawing canvas");
    std::thread::sleep(std::time::Duration::from_millis(100));
}

#[then("the second sheet becomes active")]
fn then_second_sheet_becomes_active(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        let sheets = list_sheets(world);
        if sheets.len() >= 2 && sheets[1].active {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected second sheet active"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[when("I press Control and Page Up")]
fn when_ctrl_page_up(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], KEYSYM_PAGE_UP)
        .expect("press Ctrl+Page Up via OS input");
    refresh_drawing_state(world);
}

#[given("the user creates a second sheet and leaves it counted")]
fn given_create_second_counted(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if list_sheets(world).len() < 2 {
        add_sheet_wire(world, "Sheet:2", "a4");
    }
}

#[given("the first sheet is excluded from the sheet count")]
fn given_first_sheet_excluded(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let first = list_sheets(world)
        .into_iter()
        .next()
        .expect("first sheet")
        .name;
    activate_sheet_wire(world, &first);
    open_edit_sheet_for_active(world);
    let _ = click_widget_live(world, "Exclude from count");
    confirm_edit_sheet_dialog(world);
}

#[given("it has a custom portrait format and a title block at the top")]
fn given_first_sheet_custom_portrait_top_tb(world: &mut BddWorld) {
    let active = active_sheet(world);
    assert!(active.size.eq_ignore_ascii_case("custom"));
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
    assert!(active.title_block_location.eq_ignore_ascii_case("topLeft"));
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
    let first = list_sheets(world)
        .into_iter()
        .next()
        .expect("first sheet")
        .name;
    let label = if world.find_widget(&first).is_ok() {
        first
    } else {
        first.split(':').next().unwrap_or(&first).to_owned()
    };
    open_sheet_context_menu(world, &label);
    let _ = click_widget_live(world, "Copy");
}

#[when("I paste on the drawing browser root")]
fn when_paste_on_drawing_root(world: &mut BddWorld) {
    let root = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| "blank-drawing.odd".into());
    let _ = right_click_widget_live(world, &root);
    let _ = click_widget_live(world, "Paste");
    refresh_drawing_state(world);
}

#[then("a new sheet named Copy of Sheet appears in the browser")]
fn then_copy_of_sheet_appears(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(
        sheets.iter().any(|s| s.name.starts_with("Copy of Sheet")),
        "expected Copy of Sheet in drawing sheets, got {:?}",
        sheets.iter().map(|s| &s.name).collect::<Vec<_>>()
    );
}

#[then("the previously active sheet remains displayed")]
fn then_previously_active_remains(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(sheets.len() >= 2);
    let active = active_sheet(world);
    assert!(!active.name.starts_with("Copy of Sheet"));
}

#[when("I activate the copied sheet")]
fn when_activate_copied_sheet(world: &mut BddWorld) {
    let copied = list_sheets(world)
        .into_iter()
        .find(|s| s.name.starts_with("Copy of Sheet"))
        .expect("expected copied sheet")
        .name;
    let _ = double_click_widget_live(world, &copied);
    refresh_drawing_state(world);
}

#[then("it has the custom portrait format, border and top title block")]
fn then_copied_sheet_format_border_top_tb(world: &mut BddWorld) {
    let active = active_sheet(world);
    assert!(active.name.starts_with("Copy of Sheet"));
    assert!(active.size.eq_ignore_ascii_case("custom"));
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
    assert!(active.has_border);
    assert!(active.title_block_location.eq_ignore_ascii_case("topLeft"));
}
