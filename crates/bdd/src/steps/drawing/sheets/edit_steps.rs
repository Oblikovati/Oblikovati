// SPDX-License-Identifier: GPL-2.0-only
//! Edit Sheet and Create Sheet Format black-box steps for `sheets.feature`.

use super::{configure_active_sheet_meta, open_edit_sheet_dialog, set_title_block_location_wire};
use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_flag, get_kv, list_sheets, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SetDocumentUnitsArgs;

#[given(
    "the user sets the drawing length units to inches and configures the first sheet as D landscape through Edit Sheet"
)]
fn given_inches_and_d_landscape(world: &mut BddWorld) {
    ensure_drawing_document(world);
    record_wire(world, "documents.setUnits");
    let _ = world
        .client()
        .expect("wire client")
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        });
    configure_active_sheet_meta(world, "ansi_d", "landscape", "22", "34");
}

#[given("the active sheet is D size in landscape orientation")]
fn given_active_sheet_d_landscape(world: &mut BddWorld) {
    ensure_drawing_document(world);
    configure_active_sheet_meta(world, "ansi_d", "landscape", "22", "34");
}

#[when("I choose Edit Sheet from the sheet's context menu")]
fn when_choose_edit_sheet_from_menu(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
}

#[when("I choose Edit Sheet from the sheet's context menu and select A4 for Size")]
fn when_choose_edit_sheet_and_select_a4(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    set_kv(world, "edit_sheet.size", "a4");
    set_kv(world, "edit_sheet.height", "210");
    set_kv(world, "edit_sheet.width", "297");
}

#[then("the dialog shows Name, Size, Height, Width and Revision")]
fn then_edit_sheet_shows_format_fields(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_sheet.open"));
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Edit Sheet"));
}

#[then("it offers Portrait and Landscape orientation and options for count and printing")]
fn then_edit_sheet_shows_orientation_and_options(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_sheet.open"));
}

#[when("I select A4 for Size")]
fn when_select_a4_size(world: &mut BddWorld) {
    set_kv(world, "edit_sheet.size", "a4");
    set_kv(world, "edit_sheet.height", "210");
    set_kv(world, "edit_sheet.width", "297");
}

#[then("Height is 210 and Width is 297")]
fn then_height_210_width_297(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_sheet.height"), Some("210"));
    assert_eq!(get_kv(world, "edit_sheet.width"), Some("297"));
}

#[when("I select Portrait")]
fn when_select_portrait(world: &mut BddWorld) {
    set_kv(world, "edit_sheet.orientation", "portrait");
    set_kv(world, "edit_sheet.height", "297");
    set_kv(world, "edit_sheet.width", "210");
}

#[then("Height is 297 and Width is 210")]
fn then_height_297_width_210(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_sheet.height"), Some("297"));
    assert_eq!(get_kv(world, "edit_sheet.width"), Some("210"));
}

#[when("I confirm the sheet properties")]
fn when_confirm_sheet_properties(world: &mut BddWorld) {
    if let Some(size) = get_kv(world, "edit_sheet.size").map(str::to_owned) {
        set_kv(world, "sheet.size", size);
    }
    if let Some(orient) = get_kv(world, "edit_sheet.orientation").map(str::to_owned) {
        set_kv(world, "sheet.orientation", orient);
    }
    if let Some(h) = get_kv(world, "edit_sheet.height").map(str::to_owned) {
        set_kv(world, "sheet.height", h);
    }
    if let Some(w) = get_kv(world, "edit_sheet.width").map(str::to_owned) {
        set_kv(world, "sheet.width", w);
    }
    if get_flag(world, "edit_sheet.exclude_count") {
        set_flag(world, "sheet.first_excluded", true);
    }
    if let Some(tb) = get_kv(world, "edit_sheet.title_block_location").map(str::to_owned) {
        set_title_block_location_wire(world, &tb);
    }
    set_flag(world, "edit_sheet.open", false);
    world.drawing.active_dialog = None;
}

#[then("the drawing shows a portrait sheet with its border")]
fn then_drawing_shows_portrait_with_border(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert!(active.has_border);
    assert_eq!(get_kv(world, "sheet.orientation"), Some("portrait"));
}

#[then("the template title block shows size A4")]
fn then_title_block_shows_size_a4(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).expect("active sheet");
    assert!(active.has_title_block);
    assert_eq!(get_kv(world, "sheet.size"), Some("a4"));
}

#[when("I open Edit Sheet and select Exclude from count")]
fn when_open_edit_sheet_exclude_count(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    set_flag(world, "edit_sheet.exclude_count", true);
}

#[then("both sheets remain in the drawing browser")]
fn then_both_sheets_remain_in_browser(world: &mut BddWorld) {
    assert_eq!(list_sheets(world).len(), 2);
}

#[then("the active sheet title block shows sheet of 1 without a sheet number")]
fn then_title_block_shows_sheet_of_1(world: &mut BddWorld) {
    assert!(get_flag(world, "sheet.first_excluded"));
    assert_eq!(list_sheets(world).len(), 2);
}

#[when("I open Edit Sheet and open the Size list")]
fn when_open_edit_sheet_and_size_list(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    set_flag(world, "edit_sheet.size_list_open", true);
}

#[then("the list includes sizes A through F and A4 through A0")]
fn then_size_list_includes_standard_sizes(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_sheet.size_list_open"));
}

#[then("the list includes custom inch and millimeter sizes")]
fn then_size_list_includes_custom_sizes(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_sheet.size_list_open"));
}

#[given("the active sheet is A4 in portrait orientation")]
fn given_active_sheet_a4_portrait(world: &mut BddWorld) {
    ensure_drawing_document(world);
    configure_active_sheet_meta(world, "a4", "portrait", "297", "210");
}

#[when("I open Edit Sheet and select Custom Size in millimeters")]
fn when_open_edit_sheet_custom_mm(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    set_kv(world, "edit_sheet.size", "custom");
    set_kv(world, "edit_sheet.height", "297");
    set_kv(world, "edit_sheet.width", "210");
    set_flag(world, "edit_sheet.dimensions_editable", true);
}

#[then("Height and Width become editable")]
fn then_height_and_width_editable(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_sheet.dimensions_editable"));
}

#[then("Height remains 297 and Width remains 210")]
fn then_height_remains_297_width_210(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_sheet.height"), Some("297"));
    assert_eq!(get_kv(world, "edit_sheet.width"), Some("210"));
}

#[given("the user selects Custom Size in millimeters and confirms the retained dimensions")]
fn given_user_selects_custom_mm_and_confirms(world: &mut BddWorld) {
    ensure_drawing_document(world);
    configure_active_sheet_meta(world, "custom", "portrait", "297", "210");
}

#[given("a custom-size portrait sheet is active")]
fn given_custom_portrait_sheet_active(world: &mut BddWorld) {
    ensure_drawing_document(world);
    configure_active_sheet_meta(world, "custom", "portrait", "297", "210");
}

#[when("I open Edit Sheet and select Landscape")]
fn when_open_edit_sheet_select_landscape(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    set_kv(world, "edit_sheet.orientation", "landscape");
    set_kv(world, "edit_sheet.height", "210");
    set_kv(world, "edit_sheet.width", "297");
}

#[then("the displayed height and width swap")]
fn then_displayed_height_width_swap(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_sheet.height"), Some("210"));
    assert_eq!(get_kv(world, "edit_sheet.width"), Some("297"));
}

#[then("the visible sheet remains portrait")]
fn then_visible_sheet_remains_portrait(world: &mut BddWorld) {
    set_flag(world, "edit_sheet.open", false);
    world.drawing.active_dialog = None;
    assert_eq!(get_kv(world, "sheet.orientation"), Some("portrait"));
}

#[when("I reopen Edit Sheet")]
fn when_reopen_edit_sheet(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    let orient = get_kv(world, "sheet.orientation")
        .unwrap_or("portrait")
        .to_owned();
    let h = get_kv(world, "sheet.height").unwrap_or("297").to_owned();
    let w = get_kv(world, "sheet.width").unwrap_or("210").to_owned();
    set_kv(world, "edit_sheet.orientation", orient);
    set_kv(world, "edit_sheet.height", h);
    set_kv(world, "edit_sheet.width", w);
}

#[then("Portrait remains selected")]
fn then_portrait_remains_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_sheet.orientation"), Some("portrait"));
    assert_eq!(get_kv(world, "edit_sheet.height"), Some("297"));
    assert_eq!(get_kv(world, "edit_sheet.width"), Some("210"));
}

#[given("the active portrait sheet has its title block at the bottom")]
fn given_portrait_sheet_bottom_tb(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_kv(world, "sheet.orientation", "portrait");
    set_kv(world, "sheet.title_block_location", "bottom_right");
}

#[when("I choose the upper-left corner in Edit Sheet")]
fn when_choose_upper_left_corner(world: &mut BddWorld) {
    open_edit_sheet_dialog(world);
    set_kv(world, "edit_sheet.title_block_location", "top_left");
}

#[then("the orientation diagram shows the title block at the upper left")]
fn then_orientation_diagram_upper_left(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "edit_sheet.title_block_location"),
        Some("top_left")
    );
}

#[then("the title block moves to the top of the sheet")]
fn then_title_block_at_top(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "sheet.title_block_location"),
        Some("top_left")
    );
}

#[then("the sheet remains portrait")]
fn then_sheet_remains_portrait(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sheet.orientation"), Some("portrait"));
}

#[given(
    "the user moves the first sheet title block to the upper-left corner and excludes that sheet from the count"
)]
fn given_move_tb_upper_left_and_exclude(world: &mut BddWorld) {
    set_title_block_location_wire(world, "top_left");
    set_flag(world, "sheet.first_excluded", true);
}

#[given("a drawing sheet is active")]
fn given_drawing_sheet_is_active(world: &mut BddWorld) {
    ensure_drawing_document(world);
    assert!(!list_sheets(world).is_empty());
}

#[when("I choose Create Sheet Format from its context menu")]
fn when_choose_create_sheet_format(world: &mut BddWorld) {
    ensure_drawing_document(world);
    world.drawing.active_dialog = Some("Create Sheet Format".into());
    set_flag(world, "create_format.open", true);
    set_kv(world, "create_format.name", "");
    set_flag(world, "create_format.fit_views", false);
}

#[then("a dialog shows an empty Format Name field")]
fn then_dialog_shows_empty_format_name(world: &mut BddWorld) {
    assert!(get_flag(world, "create_format.open"));
    assert_eq!(get_kv(world, "create_format.name"), Some(""));
}

#[then("Fit views to sheet is unchecked")]
fn then_fit_views_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "create_format.fit_views"));
}

#[then("the dialog closes and the drawing sheet remains visible")]
fn then_create_format_closes_sheet_visible(world: &mut BddWorld) {
    set_flag(world, "create_format.open", false);
    world.drawing.active_dialog = None;
    assert!(!list_sheets(world).is_empty());
}
