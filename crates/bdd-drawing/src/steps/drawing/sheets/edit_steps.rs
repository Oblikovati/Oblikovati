// SPDX-License-Identifier: GPL-2.0-only
//! Edit Sheet and Create Sheet Format black-box steps for `sheets.feature`.

use super::{
    active_sheet, confirm_edit_sheet_dialog, open_edit_sheet_for_active, open_sheet_context_menu,
    select_edit_sheet_size, set_title_block_location_wire, wait_for_title_text,
};
use crate::steps::{drawing::panel_fields::open_options, expect};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_drawing_document,
        list_sheets, record_wire, wait_for_widget,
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
    world
        .client()
        .expect("wire client")
        .documents()
        .set_units(&SetDocumentUnitsArgs {
            length_unit: Some(Box::new("in".into())),
            ..Default::default()
        })
        .expect("documents.setUnits should succeed");
    open_edit_sheet_for_active(world);
    select_edit_sheet_size(world, "D");
    let _ = click_widget_live(world, "Landscape");
    confirm_edit_sheet_dialog(world);
}

#[given("the active sheet is D size in landscape orientation")]
fn given_active_sheet_d_landscape(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let active = active_sheet(world);
    assert!(active.size.eq_ignore_ascii_case("ansiD"));
    assert!(active.orientation.eq_ignore_ascii_case("landscape"));
}

#[when("I choose Edit Sheet from the sheet's context menu")]
fn when_choose_edit_sheet_from_menu(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
}

#[when("I choose Edit Sheet from the sheet's context menu and select A4 for Size")]
fn when_choose_edit_sheet_and_select_a4(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    select_edit_sheet_size(world, "A4");
}

#[then("the dialog shows Name, Size, Height, Width and Revision")]
fn then_edit_sheet_shows_format_fields(world: &mut BddWorld) {
    for label in ["Edit Sheet", "Name", "Size", "Height", "Width", "Revision"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it offers Portrait and Landscape orientation and options for count and printing")]
fn then_edit_sheet_shows_orientation_and_options(world: &mut BddWorld) {
    for label in [
        "Portrait",
        "Landscape",
        "Exclude from count",
        "Exclude from printing",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I select A4 for Size")]
fn when_select_a4_size(world: &mut BddWorld) {
    select_edit_sheet_size(world, "A4");
}

#[then("Height is 210 and Width is 297")]
fn then_height_210_width_297(world: &mut BddWorld) {
    expect::field_value(world, "Height", "210");
    expect::field_value(world, "Width", "297");
}

#[when("I select Portrait")]
fn when_select_portrait(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Portrait");
}

#[then("Height is 297 and Width is 210")]
fn then_height_297_width_210(world: &mut BddWorld) {
    expect::field_value(world, "Height", "297");
    expect::field_value(world, "Width", "210");
}

#[when("I confirm the sheet properties")]
fn when_confirm_sheet_properties(world: &mut BddWorld) {
    confirm_edit_sheet_dialog(world);
}

#[then("the drawing shows a portrait sheet with its border")]
fn then_drawing_shows_portrait_with_border(world: &mut BddWorld) {
    let active = active_sheet(world);
    assert!(active.has_border, "expected sheet border");
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
    assert!(active.height_mm > active.width_mm);
    capture_drawing_frame(world, "drawing-sheets-portrait-border");
}

#[then("the template title block shows size A4")]
fn then_title_block_shows_size_a4(world: &mut BddWorld) {
    assert!(active_sheet(world).has_title_block);
    wait_for_title_text(world, "Size A4");
}

#[when("I open Edit Sheet and select Exclude from count")]
fn when_open_edit_sheet_exclude_count(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    let _ = click_widget_live(world, "Exclude from count");
}

#[then("both sheets remain in the drawing browser")]
fn then_both_sheets_remain_in_browser(world: &mut BddWorld) {
    for sheet in list_sheets(world) {
        expect::browser_rows(world, &[&sheet.name], true);
    }
    assert_eq!(list_sheets(world).len(), 2);
}

#[then("the active sheet title block shows sheet of 1 without a sheet number")]
fn then_title_block_shows_sheet_of_1(world: &mut BddWorld) {
    wait_for_title_text(world, "Sheet of 1");
    capture_drawing_frame(world, "drawing-sheets-excluded-title-block");
}

#[when("I open Edit Sheet and open the Size list")]
fn when_open_edit_sheet_and_size_list(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    open_options(world, "Size");
}

#[then("the list includes sizes A through F and A4 through A0")]
fn then_size_list_includes_standard_sizes(world: &mut BddWorld) {
    let sizes = ["A", "B", "C", "D", "E", "F", "A4", "A3", "A2", "A1", "A0"];
    expect::text_shown(world, &sizes);
}

#[then("the list includes custom inch and millimeter sizes")]
fn then_size_list_includes_custom_sizes(world: &mut BddWorld) {
    expect::text_shown(world, &["Custom Size (in)", "Custom Size (mm)"]);
}

#[given("the active sheet is A4 in portrait orientation")]
fn given_active_sheet_a4_portrait(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let active = active_sheet(world);
    assert!(active.size.eq_ignore_ascii_case("a4"));
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
}

#[when("I open Edit Sheet and select Custom Size in millimeters")]
fn when_open_edit_sheet_custom_mm(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    select_edit_sheet_size(world, "Custom Size (mm)");
}

#[then("Height and Width become editable")]
fn then_height_and_width_editable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Height", "Width"], true);
}

#[then("Height remains 297 and Width remains 210")]
fn then_height_remains_297_width_210(world: &mut BddWorld) {
    expect::field_value(world, "Height", "297");
    expect::field_value(world, "Width", "210");
}

#[given("the user selects Custom Size in millimeters and confirms the retained dimensions")]
fn given_user_selects_custom_mm_and_confirms(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    select_edit_sheet_size(world, "Custom Size (mm)");
    confirm_edit_sheet_dialog(world);
}

#[given("a custom-size portrait sheet is active")]
fn given_custom_portrait_sheet_active(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let active = active_sheet(world);
    assert!(active.size.eq_ignore_ascii_case("custom"));
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
}

#[when("I open Edit Sheet and select Landscape")]
fn when_open_edit_sheet_select_landscape(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    let _ = click_widget_live(world, "Landscape");
}

#[then("the displayed height and width swap")]
fn then_displayed_height_width_swap(world: &mut BddWorld) {
    expect::field_value(world, "Height", "210");
    expect::field_value(world, "Width", "297");
}

#[then("the visible sheet remains portrait")]
fn then_visible_sheet_remains_portrait(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Sheet");
    let active = active_sheet(world);
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
}

#[when("I reopen Edit Sheet")]
fn when_reopen_edit_sheet(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
}

#[then("Portrait remains selected")]
fn then_portrait_remains_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Portrait"], true);
    expect::widget_checked(world, &["Landscape"], false);
    expect::field_value(world, "Height", "297");
    expect::field_value(world, "Width", "210");
}

#[given("the active portrait sheet has its title block at the bottom")]
fn given_portrait_sheet_bottom_tb(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let active = active_sheet(world);
    assert!(active.orientation.eq_ignore_ascii_case("portrait"));
    assert!(
        active
            .title_block_location
            .to_ascii_lowercase()
            .contains("bottom")
    );
}

#[when("I choose the upper-left corner in Edit Sheet")]
fn when_choose_upper_left_corner(world: &mut BddWorld) {
    open_edit_sheet_for_active(world);
    let _ = click_widget_live(world, "Upper Left");
}

#[then("the orientation diagram shows the title block at the upper left")]
fn then_orientation_diagram_upper_left(world: &mut BddWorld) {
    expect::widget_checked(world, &["Upper Left"], true);
    expect::widget_checked(world, &["Lower Right"], false);
}

#[then("the title block moves to the top of the sheet")]
fn then_title_block_at_top(world: &mut BddWorld) {
    let active = active_sheet(world);
    assert!(active.title_block_location.eq_ignore_ascii_case("topLeft"));
}

#[then("the sheet remains portrait")]
fn then_sheet_remains_portrait(world: &mut BddWorld) {
    assert!(
        active_sheet(world)
            .orientation
            .eq_ignore_ascii_case("portrait")
    );
}

#[given(
    "the user moves the first sheet title block to the upper-left corner and excludes that sheet from the count"
)]
fn given_move_tb_upper_left_and_exclude(world: &mut BddWorld) {
    set_title_block_location_wire(world, "topLeft");
    open_edit_sheet_for_active(world);
    let _ = click_widget_live(world, "Exclude from count");
    confirm_edit_sheet_dialog(world);
}

#[given("a drawing sheet is active")]
fn given_drawing_sheet_is_active(world: &mut BddWorld) {
    ensure_drawing_document(world);
    assert!(!list_sheets(world).is_empty());
}

#[when("I choose Create Sheet Format from its context menu")]
fn when_choose_create_sheet_format(world: &mut BddWorld) {
    let sheet = active_sheet(world).name;
    open_sheet_context_menu(world, &sheet);
    let _ = click_widget_live(world, "Create Sheet Format");
    let _ = wait_for_widget(world, "Create Sheet Format");
}

#[then("a dialog shows an empty Format Name field")]
fn then_dialog_shows_empty_format_name(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Create Sheet Format");
    assert_eq!(wait_for_widget(world, "Format Name").value, "");
}

#[then("Fit views to sheet is unchecked")]
fn then_fit_views_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Fit views to sheet"], false);
}

#[then("the dialog closes and the drawing sheet remains visible")]
fn then_create_format_closes_sheet_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Create Sheet Format");
    assert!(!list_sheets(world).is_empty());
}
