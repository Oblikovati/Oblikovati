// SPDX-License-Identifier: GPL-2.0-only
//! Edit Sheet and Create Sheet Format BDD step definitions for `features/drawing/sheets/sheets.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    BOTTOM_LEFT_TITLE_BLOCK, BOTTOM_RIGHT_TITLE_BLOCK, SHEET_LANDSCAPE, SHEET_PORTRAIT,
    SHEET_SIZE_A4, SHEET_SIZE_ANSI_D, SHEET_SIZE_CUSTOM, TOP_LEFT_TITLE_BLOCK,
    TOP_RIGHT_TITLE_BLOCK,
};

#[given(
    "the user sets the drawing length units to inches and configures the first sheet as D landscape through Edit Sheet"
)]
fn given_inches_and_d_landscape(world: &mut ApplicationWorld) {
    let id = world.active_id();
    world
        .app()
        .owner
        .set_document_units_from_gui(
            id,
            &oblikovati_api::wire::SetDocumentUnitsArgs {
                length_unit: Some(Box::new("in".into())),
                ..Default::default()
            },
        )
        .expect("set drawing length units to inches");
    world.pump(Vec::new());
    choose_edit_sheet(world, 0);
    select_size_option(world, "D");
    click_dialog_text(world, EDIT_SHEET_WIN, "Landscape");
    confirm_edit_sheet(world);
}

#[given("the active sheet is D size in landscape orientation")]
fn given_active_sheet_d_landscape(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.size, SHEET_SIZE_ANSI_D);
    assert_eq!(sheet.orientation, SHEET_LANDSCAPE);
}

#[when("I choose Edit Sheet from the sheet's context menu")]
fn when_choose_edit_sheet_from_menu(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
}

#[when("I choose Edit Sheet from the sheet's context menu and select A4 for Size")]
fn when_choose_edit_sheet_and_select_a4(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
    select_size_option(world, "A4");
}

#[then("the dialog shows Name, Size, Height, Width and Revision")]
fn then_edit_sheet_shows_format_fields(world: &mut ApplicationWorld) {
    let text = world.window_text(EDIT_SHEET_WIN);
    for field in ["Name", "Size", "Height", "Width", "Revision"] {
        assert!(
            text.contains(field),
            "expected {field:?} in Edit Sheet dialog, got {text:?}"
        );
    }
}

#[then("it offers Portrait and Landscape orientation and options for count and printing")]
fn then_edit_sheet_shows_orientation_and_options(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(EDIT_SHEET_WIN));
    for item in [
        "Portrait",
        "Landscape",
        "Exclude from count",
        "Exclude from printing",
    ] {
        assert!(
            text.contains(&compact(item)),
            "expected {item:?} in Edit Sheet dialog, got {text:?}"
        );
    }
}

#[when("I select A4 for Size")]
fn when_select_a4_size(world: &mut ApplicationWorld) {
    select_size_option(world, "A4");
}

#[then("Height is 210 and Width is 297")]
fn then_height_210_width_297(world: &mut ApplicationWorld) {
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Height"), "210");
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Width"), "297");
}

#[when("I select Portrait")]
fn when_select_portrait(world: &mut ApplicationWorld) {
    click_dialog_text(world, EDIT_SHEET_WIN, "Portrait");
}

#[then("Height is 297 and Width is 210")]
fn then_height_297_width_210(world: &mut ApplicationWorld) {
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Height"), "297");
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Width"), "210");
}

#[when("I confirm the sheet properties")]
fn when_confirm_sheet_properties(world: &mut ApplicationWorld) {
    confirm_edit_sheet(world);
}

#[then("the drawing shows a portrait sheet with its border")]
fn then_drawing_shows_portrait_with_border(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
    assert!(sheet.border);
    let [w, h] = sheet.dimensions_mm().expect("sheet dimensions");
    assert!(h > w, "expected portrait sheet height {h} > width {w}");
}

#[then("the template title block shows size A4")]
fn then_title_block_shows_size_a4(world: &mut ApplicationWorld) {
    world.expect_text("Size A4");
}

#[when("I open Edit Sheet and select Exclude from count")]
fn when_open_edit_sheet_exclude_count(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
    click_dialog_text(world, EDIT_SHEET_WIN, "Exclude from count");
}

#[then("both sheets remain in the drawing browser")]
fn then_both_sheets_remain_in_browser(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheets().len(), 2);
    let browser_text = world.window_text("Model");
    for idx in 0..2 {
        let label = doc.sheet_browser_label(idx);
        assert!(
            browser_text.contains(&label),
            "expected {label:?} in browser, got {browser_text:?}"
        );
    }
}

#[then("the active sheet title block shows sheet of 1 without a sheet number")]
fn then_title_block_shows_sheet_of_1(world: &mut ApplicationWorld) {
    world.expect_text("Sheet of 1");
    let (_, doc) = active_drawing(world);
    assert_eq!(doc.sheet_number(doc.active_sheet()), None);
}

#[when("I open Edit Sheet and open the Size list")]
fn when_open_edit_sheet_and_size_list(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
    open_size_combo(world);
}

#[then("the list includes sizes A through F and A4 through A0")]
fn then_size_list_includes_standard_sizes(world: &mut ApplicationWorld) {
    for label in ["A", "B", "C", "D", "E", "F", "A4", "A3", "A2", "A1", "A0"] {
        assert!(
            world.frame.runs.iter().any(|r| r.text.trim() == label),
            "expected standard size {label:?} in Size combo"
        );
    }
}

#[then("the list includes custom inch and millimeter sizes")]
fn then_size_list_includes_custom_sizes(world: &mut ApplicationWorld) {
    world.expect_text("Custom Size (in)");
    world.expect_text("Custom Size (mm)");
}

#[given("the active sheet is A4 in portrait orientation")]
fn given_active_sheet_a4_portrait(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.size, SHEET_SIZE_A4);
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
}

#[when("I open Edit Sheet and select Custom Size in millimeters")]
fn when_open_edit_sheet_custom_mm(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
    select_size_option(world, "Custom Size (mm)");
}

#[then("Height and Width become editable")]
fn then_height_and_width_editable(world: &mut ApplicationWorld) {
    assert!(
        field_enabled_below(world, EDIT_SHEET_WIN, "Height"),
        "expected Height input to be editable"
    );
    assert!(
        field_enabled_below(world, EDIT_SHEET_WIN, "Width"),
        "expected Width input to be editable"
    );
}

#[then("Height remains 297 and Width remains 210")]
fn then_height_remains_297_width_210(world: &mut ApplicationWorld) {
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Height"), "297");
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Width"), "210");
}

#[given("the user selects Custom Size in millimeters and confirms the retained dimensions")]
fn given_user_selects_custom_mm_and_confirms(world: &mut ApplicationWorld) {
    choose_edit_sheet(world, 0);
    select_size_option(world, "Custom Size (mm)");
    confirm_edit_sheet(world);
}

#[given("a custom-size portrait sheet is active")]
fn given_custom_portrait_sheet_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.size, SHEET_SIZE_CUSTOM);
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
}

#[when("I open Edit Sheet and select Landscape")]
fn when_open_edit_sheet_select_landscape(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
    click_dialog_text(world, EDIT_SHEET_WIN, "Landscape");
}

#[then("the displayed height and width swap")]
fn then_displayed_height_width_swap(world: &mut ApplicationWorld) {
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Height"), "210");
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Width"), "297");
}

#[then("the visible sheet remains portrait")]
fn then_visible_sheet_remains_portrait(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(EDIT_SHEET_WIN).is_none(),
        "expected Edit Sheet dialog closed"
    );
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
}

#[when("I reopen Edit Sheet")]
fn when_reopen_edit_sheet(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
}

#[then("Portrait remains selected")]
fn then_portrait_remains_selected(world: &mut ApplicationWorld) {
    assert!(world.checked("Portrait"), "expected Portrait selected");
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Height"), "297");
    assert_eq!(field_value_below(world, EDIT_SHEET_WIN, "Width"), "210");
}

#[given("the active portrait sheet has its title block at the bottom")]
fn given_portrait_sheet_bottom_tb(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
    assert!(matches!(
        sheet.title_block_at,
        BOTTOM_RIGHT_TITLE_BLOCK | BOTTOM_LEFT_TITLE_BLOCK
    ));
}

#[when("I choose the upper-left corner in Edit Sheet")]
fn when_choose_upper_left_corner(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    choose_edit_sheet(world, idx);
    click_dialog_text(world, EDIT_SHEET_WIN, "Upper Left");
}

#[then("the orientation diagram shows the title block at the upper left")]
fn then_orientation_diagram_upper_left(world: &mut ApplicationWorld) {
    assert!(world.checked("Upper Left"), "expected Upper Left selected");
    world.expect_text("TB");
}

#[then("the title block moves to the top of the sheet")]
fn then_title_block_at_top(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert!(matches!(
        sheet.title_block_at,
        TOP_LEFT_TITLE_BLOCK | TOP_RIGHT_TITLE_BLOCK
    ));
}

#[then("the sheet remains portrait")]
fn then_sheet_remains_portrait(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let sheet = &doc.sheets()[doc.active_sheet()];
    assert_eq!(sheet.orientation, SHEET_PORTRAIT);
}

#[given(
    "the user moves the first sheet title block to the upper-left corner and excludes that sheet from the count"
)]
fn given_move_tb_upper_left_and_exclude(world: &mut ApplicationWorld) {
    choose_edit_sheet(world, 0);
    click_dialog_text(world, EDIT_SHEET_WIN, "Upper Left");
    click_dialog_text(world, EDIT_SHEET_WIN, "Exclude from count");
    confirm_edit_sheet(world);
}

#[given("a drawing sheet is active")]
fn given_drawing_sheet_is_active(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(!doc.sheets().is_empty());
}

#[when("I choose Create Sheet Format from its context menu")]
fn when_choose_create_sheet_format(world: &mut ApplicationWorld) {
    let idx = active_drawing(world).1.active_sheet();
    open_sheet_context_menu(world, idx);
    click_text_wayland(world, "Create Sheet Format");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        window_geometry(CREATE_FORMAT_WIN).is_some(),
        "expected Create Sheet Format dialog open"
    );
}

#[then("a dialog shows an empty Format Name field")]
fn then_dialog_shows_empty_format_name(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(CREATE_FORMAT_WIN));
    assert!(
        text.contains(&compact("Format Name")),
        "expected Format Name in Create Sheet Format dialog, got {text:?}"
    );
    assert!(
        field_value_below(world, CREATE_FORMAT_WIN, "Format Name").is_empty(),
        "expected empty Format Name field"
    );
}

#[then("Fit views to sheet is unchecked")]
fn then_fit_views_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Fit views to sheet");
    assert!(
        !world.checked("Fit views to sheet"),
        "expected Fit views to sheet unchecked"
    );
}

#[then("the dialog closes and the drawing sheet remains visible")]
fn then_create_format_closes_sheet_visible(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(CREATE_FORMAT_WIN).is_none(),
        "expected Create Sheet Format dialog closed"
    );
    world.expect_text("Title:");
}
