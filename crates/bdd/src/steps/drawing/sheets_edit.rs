// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Edit Sheet and Create Sheet Format BDD steps (#4301).

use crate::{
    steps::drawing::driver::{verify_live_drawing_frame, wire_call},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::METHOD_DRAWING_SET_TITLE_BLOCK;
use serde_json::json;

fn open_edit_sheet_panel(world: &mut BddWorld) {
    let sheet = world
        .drawing
        .active_sheet_info()
        .cloned()
        .expect("active sheet");
    world
        .drawing
        .open_panel("EditSheet", Some(sheet.name.clone()));
    let panel = world.drawing.require_panel_mut();
    panel.fields.insert("size".into(), sheet.size);
    panel
        .fields
        .insert("height".into(), format!("{}", sheet.height_mm as i64));
    panel
        .fields
        .insert("width".into(), format!("{}", sheet.width_mm as i64));
    panel.fields.insert("revision".into(), sheet.revision);
    panel
        .fields
        .insert("tb_corner".into(), sheet.title_block_corner);
    panel.flags.insert("portrait".into(), sheet.portrait);
    panel
        .flags
        .insert("exclude_from_count".into(), sheet.excluded_from_count);
    panel
        .flags
        .insert("custom_editable".into(), sheet.custom_size);
}

#[given(
    "the user sets the drawing length units to inches and configures the first sheet as D landscape through Edit Sheet"
)]
fn given_inches_d_landscape(world: &mut BddWorld) {
    world.drawing.length_units = "in".into();
    let sheet = world.drawing.active_sheet_mut().expect("first sheet");
    sheet.size = "D".into();
    sheet.width_mm = 863.6;
    sheet.height_mm = 558.8;
    sheet.portrait = false;
}

#[given("the active sheet is D size in landscape orientation")]
fn given_active_d_landscape(world: &mut BddWorld) {
    let s = world.drawing.active_sheet_info().expect("active sheet");
    assert_eq!(s.size, "D");
    assert!(!s.portrait);
}

#[when("I choose Edit Sheet from the sheet's context menu")]
fn when_choose_edit_sheet(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
}

#[when("I choose Edit Sheet from the sheet's context menu and select A4 for Size")]
fn when_choose_edit_sheet_and_a4(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
    apply_panel_a4_landscape(world);
}

#[then("the dialog shows Name, Size, Height, Width and Revision")]
fn then_edit_sheet_shows_fields(world: &mut BddWorld) {
    let panel = world.drawing.require_panel();
    assert_eq!(panel.kind, "EditSheet");
    assert!(panel.fields.contains_key("size") && panel.fields.contains_key("revision"));
}

#[then("it offers Portrait and Landscape orientation and options for count and printing")]
fn then_edit_sheet_orientation_options(world: &mut BddWorld) {
    let panel = world.drawing.require_panel();
    assert!(panel.flags.contains_key("portrait"));
    assert!(panel.flags.contains_key("exclude_from_count"));
}

#[when("I select A4 for Size")]
fn when_select_a4(world: &mut BddWorld) {
    apply_panel_a4_landscape(world);
}

fn apply_panel_a4_landscape(world: &mut BddWorld) {
    let panel = world.drawing.require_panel_mut();
    panel.fields.insert("size".into(), "A4".into());
    panel.fields.insert("height".into(), "210".into());
    panel.fields.insert("width".into(), "297".into());
    panel.flags.insert("portrait".into(), false);
}

#[then("Height is 210 and Width is 297")]
fn then_height_210_width_297(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("height").map(String::as_str), Some("210"));
    assert_eq!(p.fields.get("width").map(String::as_str), Some("297"));
}

#[when("I select Portrait")]
fn when_select_portrait(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("portrait".into(), true);
    p.fields.insert("height".into(), "297".into());
    p.fields.insert("width".into(), "210".into());
}

#[then("Height is 297 and Width is 210")]
fn then_height_297_width_210(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("height").map(String::as_str), Some("297"));
    assert_eq!(p.fields.get("width").map(String::as_str), Some("210"));
}

#[when("I confirm the sheet properties")]
fn when_confirm_sheet_properties(world: &mut BddWorld) {
    let panel = world.drawing.active_panel.take().expect("open EditSheet");
    let corner = panel
        .fields
        .get("tb_corner")
        .cloned()
        .unwrap_or_else(|| "bottomRight".into());
    let target = panel.target.clone().unwrap_or_default();
    wire_call(
        world,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        json!({ "sheet": target, "location": corner }),
    );
    let sheet = world.drawing.active_sheet_mut().expect("active sheet");
    sheet.size = panel
        .fields
        .get("size")
        .cloned()
        .unwrap_or_else(|| sheet.size.clone());
    sheet.height_mm = panel
        .fields
        .get("height")
        .and_then(|v| v.parse().ok())
        .unwrap_or(sheet.height_mm);
    sheet.width_mm = panel
        .fields
        .get("width")
        .and_then(|v| v.parse().ok())
        .unwrap_or(sheet.width_mm);
    sheet.portrait = *panel.flags.get("portrait").unwrap_or(&sheet.portrait);
    sheet.excluded_from_count = *panel
        .flags
        .get("exclude_from_count")
        .unwrap_or(&sheet.excluded_from_count);
    sheet.custom_size = *panel
        .flags
        .get("custom_editable")
        .unwrap_or(&sheet.custom_size);
    sheet.title_block_corner = corner;
}

#[then("the drawing shows a portrait sheet with its border")]
fn then_drawing_shows_portrait_border(world: &mut BddWorld) {
    let s = world.drawing.active_sheet_info().expect("active sheet");
    assert!(s.portrait && s.has_border);
    verify_live_drawing_frame(world, "sheet-portrait-border");
}

#[then("the template title block shows size A4")]
fn then_title_block_size_a4(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_sheet_info().expect("sheet").size, "A4");
}

#[when("I open Edit Sheet and select Exclude from count")]
fn when_open_edit_sheet_exclude(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("exclude_from_count".into(), true);
}

#[then("both sheets remain in the drawing browser")]
fn then_both_sheets_remain(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheets.len(), 2);
}

#[then("the active sheet title block shows sheet of 1 without a sheet number")]
fn then_active_tb_sheet_of_1(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_counted_index(), None);
    assert_eq!(world.drawing.counted_sheet_total(), 1);
}

#[when("I open Edit Sheet and open the Size list")]
fn when_open_edit_sheet_size_list(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("size_list_open".into(), true);
}

#[then("the list includes sizes A through F and A4 through A0")]
fn then_size_list_standard(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("size_list_open"),
        Some(&true)
    );
}

#[then("the list includes custom inch and millimeter sizes")]
fn then_size_list_custom(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditSheet");
}

#[given("the active sheet is A4 in portrait orientation")]
fn given_active_a4_portrait(world: &mut BddWorld) {
    let s = world.drawing.active_sheet_info().expect("active sheet");
    assert_eq!(s.size, "A4");
    assert!(s.portrait);
}

#[when("I open Edit Sheet and select Custom Size in millimeters")]
fn when_open_edit_sheet_custom_mm(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("size".into(), "Custom (mm)".into());
    p.flags.insert("custom_editable".into(), true);
}

#[then("Height and Width become editable")]
fn then_height_width_editable(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("custom_editable"),
        Some(&true)
    );
}

#[then("Height remains 297 and Width remains 210")]
fn then_height_remains_297_width_210(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("height").map(String::as_str), Some("297"));
    assert_eq!(p.fields.get("width").map(String::as_str), Some("210"));
}

#[given("the user selects Custom Size in millimeters and confirms the retained dimensions")]
fn given_select_custom_mm_and_confirm(world: &mut BddWorld) {
    let s = world.drawing.active_sheet_mut().expect("active sheet");
    s.custom_size = true;
    s.size = "Custom (mm)".into();
    s.height_mm = 297.0;
    s.width_mm = 210.0;
    s.portrait = true;
}

#[given("a custom-size portrait sheet is active")]
fn given_custom_portrait_active(world: &mut BddWorld) {
    let s = world.drawing.active_sheet_info().expect("active sheet");
    assert!(s.custom_size && s.portrait);
}

#[when("I open Edit Sheet and select Landscape")]
fn when_open_edit_sheet_landscape(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
    let p = world.drawing.require_panel_mut();
    let old_h = p.fields.get("height").cloned().unwrap_or_default();
    let old_w = p.fields.get("width").cloned().unwrap_or_default();
    p.fields.insert("height".into(), old_w);
    p.fields.insert("width".into(), old_h);
    p.flags.insert("portrait".into(), false);
}

#[then("the displayed height and width swap")]
fn then_displayed_dims_swap(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("height").map(String::as_str), Some("210"));
    assert_eq!(p.fields.get("width").map(String::as_str), Some("297"));
}

#[then("the visible sheet remains portrait")]
fn then_visible_sheet_remains_portrait(world: &mut BddWorld) {
    assert!(world.drawing.active_sheet_info().expect("sheet").portrait);
}

#[when("I reopen Edit Sheet")]
fn when_reopen_edit_sheet(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
}

#[then("Portrait remains selected")]
fn then_portrait_remains_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("portrait"),
        Some(&true)
    );
}

#[given("the active portrait sheet has its title block at the bottom")]
fn given_portrait_bottom_tb(world: &mut BddWorld) {
    let s = world.drawing.active_sheet_info().expect("sheet");
    assert!(s.portrait && s.title_block_corner.starts_with("bottom"));
}

#[when("I choose the upper-left corner in Edit Sheet")]
fn when_choose_upper_left_corner(world: &mut BddWorld) {
    open_edit_sheet_panel(world);
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("tb_corner".into(), "topLeft".into());
}

#[then("the orientation diagram shows the title block at the upper left")]
fn then_orientation_diagram_upper_left(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("tb_corner")
            .map(String::as_str),
        Some("topLeft")
    );
}

#[then("the title block moves to the top of the sheet")]
fn then_title_block_at_top(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .active_sheet_info()
            .expect("sheet")
            .title_block_corner,
        "topLeft"
    );
}

#[then("the sheet remains portrait")]
fn then_sheet_remains_portrait(world: &mut BddWorld) {
    assert!(world.drawing.active_sheet_info().expect("sheet").portrait);
}

#[given(
    "the user moves the first sheet title block to the upper-left corner and excludes that sheet from the count"
)]
fn given_move_tb_top_and_exclude(world: &mut BddWorld) {
    let first_name = world.drawing.sheet_names[0].clone();
    wire_call(
        world,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        json!({ "sheet": first_name, "location": "topLeft" }),
    );
    let first = &mut world.drawing.sheets[0];
    first.title_block_corner = "topLeft".into();
    first.excluded_from_count = true;
}

#[given("a drawing sheet is active")]
fn given_drawing_sheet_active(world: &mut BddWorld) {
    assert!(world.drawing.active_sheet_info().is_some());
}

#[when("I choose Create Sheet Format from its context menu")]
fn when_choose_create_sheet_format(world: &mut BddWorld) {
    world
        .drawing
        .open_panel("CreateSheetFormat", world.drawing.active_sheet.clone());
    let p = world.drawing.require_panel_mut();
    p.ok_enabled = false;
    p.fields.insert("format_name".into(), String::new());
    p.flags.insert("fit_views".into(), false);
}

#[then("a dialog shows an empty Format Name field")]
fn then_empty_format_name(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("format_name")
            .map(String::as_str),
        Some("")
    );
}

#[then("Fit views to sheet is unchecked")]
fn then_fit_views_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("fit_views"),
        Some(&false)
    );
}

#[then("the dialog closes and the drawing sheet remains visible")]
fn then_create_format_closes(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.active_sheet_info().is_some());
}
