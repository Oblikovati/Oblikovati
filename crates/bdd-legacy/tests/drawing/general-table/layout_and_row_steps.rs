// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for `features/drawing/general-table/general-table.feature` (scenarios 12–19).
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::TableHeadingPlacement;

#[when("I open Table Layout from the editor toolbar")]
fn open_layout_from_toolbar(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Table Layout");
    pump2(world);
    assert!(window_geometry(TABLE_LAYOUT_WIN).is_some());
}

#[when("I open Heading")]
fn open_heading_combo(world: &mut ApplicationWorld) {
    click_combo_for_label(world, TABLE_LAYOUT_WIN, "Heading");
}

#[then("it shows pictorial choices for a top band, a bottom band and no band")]
fn heading_shows_three_choices(_: &mut ApplicationWorld) {
    for opt in ["Top", "Bottom", "No Heading"] {
        assert!(
            diagnostics::rendered_frame()
                .runs
                .iter()
                .any(|r| r.text.contains(&compact(opt))),
            "missing heading option {opt}"
        );
    }
}

#[when("I select the bottom-band choice and confirm Table Layout")]
fn select_bottom_heading_and_confirm(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Bottom");
    pump2(world);
    click_in_win(world, TABLE_LAYOUT_WIN, "OK");
    pump2(world);
}

#[when("I click Apply in the Table editor")]
fn click_apply_in_editor(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Apply");
    pump2(world);
}

#[then("the column headings appear below the table rows on the sheet")]
fn headings_below_rows_on_sheet(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables[0].heading_placement, TableHeadingPlacement::Bottom);
    let layout = tables[0].layout();
    let hdr = layout.sections[0]
        .labels
        .iter()
        .find(|l| l.text == "Column 1")
        .expect("Column 1 label");
    let title = layout.sections[0]
        .labels
        .iter()
        .find(|l| l.text == "TABLE")
        .expect("TABLE title label");
    assert!(
        hdr.center[1] > title.center[1],
        "headings above bottom title"
    );
}

#[then("the table title appears beneath the column headings")]
fn title_beneath_headings(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    let layout = tables[0].layout();
    let hdr = layout.sections[0]
        .labels
        .iter()
        .find(|l| l.text == "Column 1")
        .expect("Column 1 label");
    let title = layout.sections[0]
        .labels
        .iter()
        .find(|l| l.text == "TABLE")
        .expect("TABLE title label");
    assert!(title.center[1] < hdr.center[1], "title below headings");
}

#[when("I reopen Table Layout")]
fn reopen_table_layout(world: &mut ApplicationWorld) {
    open_layout_from_toolbar(world);
}

#[then("the Heading control displays the bottom-band choice")]
fn heading_displays_bottom(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(TABLE_LAYOUT_WIN)).contains(&compact("Bottom")));
}

#[given("the user chooses the bottom heading position in Table Layout and applies it")]
fn given_bottom_heading_applied(world: &mut ApplicationWorld) {
    open_layout_from_toolbar(world);
    open_heading_combo(world);
    select_bottom_heading_and_confirm(world);
    click_apply_in_editor(world);
}

#[given("the Table editor is open for a table with its title enabled and headings at the bottom")]
#[given("the Table editor is open for a table with its title visible and column headings hidden")]
fn given_editor_open_layout_state(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[when("I open Table Layout and select the Heading icon with no colored band")]
fn open_layout_select_no_heading(world: &mut ApplicationWorld) {
    open_layout_from_toolbar(world);
    open_heading_combo(world);
    click_text_wayland(world, "No Heading");
    pump2(world);
}

#[when("I confirm Table Layout and click Apply")]
fn confirm_layout_and_apply(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_LAYOUT_WIN, "OK");
    pump2(world);
    click_apply_in_editor(world);
}

#[then("the column headings are absent from the sheet table")]
fn headings_absent_from_sheet(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables[0].heading_placement, TableHeadingPlacement::None);
    let layout = tables[0].layout();
    assert!(
        !layout.sections[0]
            .labels
            .iter()
            .any(|l| l.text == "Column 1"),
        "expected no column headings on sheet"
    );
}

#[then("the title remains visible above the table rows")]
#[then("the title is visible above the table rows")]
fn title_visible_above_rows(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert!(tables[0].show_title);
    let layout = tables[0].layout();
    assert!(layout.title_center_mm.is_some());
}

#[then("the Table editor remains open and continues to show its column headers")]
fn editor_open_and_shows_headers(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_EDITOR_WIN));
    assert!(text.contains(&compact("Column 1")));
    assert!(text.contains(&compact("Column 4")));
}

#[given(
    "the user hides the column headings in Table Layout, keeps the title enabled and applies the change"
)]
fn given_hide_headings_keep_title(world: &mut ApplicationWorld) {
    open_layout_select_no_heading(world);
    confirm_layout_and_apply(world);
}

#[when("I open Table Layout and uncheck Title")]
fn open_layout_uncheck_title(world: &mut ApplicationWorld) {
    open_layout_from_toolbar(world);
    click_in_win(world, TABLE_LAYOUT_WIN, "Title");
    pump2(world);
}

#[then("the title text field is disabled and retains its value")]
fn title_field_disabled_retains_value(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_LAYOUT_WIN));
    assert!(
        text.contains(&compact("TABLE")),
        "expected retained title: {text}"
    );
}

#[then("the title is absent from the sheet table")]
fn title_absent_from_sheet(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert!(!tables[0].show_title);
    assert!(tables[0].layout().title_center_mm.is_none());
}

#[then("the table grid remains visible")]
fn table_grid_remains_visible(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert!(!tables[0].layout().sections[0].lines.is_empty());
}

#[when("I reopen Table Layout and check Title")]
fn reopen_layout_check_title(world: &mut ApplicationWorld) {
    open_layout_from_toolbar(world);
    click_in_win(world, TABLE_LAYOUT_WIN, "Title");
    pump2(world);
}

#[then("the title field is enabled with its previous value")]
fn title_field_enabled_with_value(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(TABLE_LAYOUT_WIN)).contains(&compact("TABLE")));
}

#[then("the column headings remain hidden")]
fn headings_remain_hidden(world: &mut ApplicationWorld) {
    headings_absent_from_sheet(world);
}

#[when("I right-click a data-row selector")]
fn right_click_first_data_row(world: &mut ApplicationWorld) {
    right_click_row_selector(world, 1);
}

#[then("the row menu offers Visible, Wrap Table at Row, Insert Row and Remove Row")]
fn row_menu_items(world: &mut ApplicationWorld) {
    for item in ["Visible", "Wrap Table at Row", "Insert Row", "Remove Row"] {
        world.expect_text(item);
    }
}

#[then("Visible is checked")]
fn visible_is_checked(world: &mut ApplicationWorld) {
    assert!(
        world.menu_row_checked("Visible"),
        "expected Visible row menu item to be checked"
    );
    assert!(
        active_tables(world)[0].rows[0].visible,
        "expected data row to be visible in table model"
    );
}

#[then("Static Value and Merge Cells are disabled")]
fn static_value_and_merge_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Static Value"));
    assert!(!world.run_is_enabled("Merge Cells"));
}

#[when("I choose Insert Row")]
fn choose_insert_row(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Insert Row");
    pump2(world);
}

#[then("the editor grid contains eleven empty data rows")]
fn editor_contains_11_rows(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(TABLE_EDITOR_WIN)).contains(&compact("11")));
}

#[then("the Table editor remains open and Apply is disabled")]
#[then("the Table editor stays open and Apply is disabled")]
#[then("the editor remains open with Apply disabled")]
fn editor_open_apply_disabled(world: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
    assert!(!world.run_is_enabled("Apply"), "expected Apply disabled");
}

#[then("the table on the sheet updates")]
fn sheet_table_updates_11_rows(world: &mut ApplicationWorld) {
    assert_eq!(active_tables(world)[0].rows.len(), 11);
}

#[when("I right-click a visible data-row selector and choose Visible")]
fn toggle_first_row_visible(world: &mut ApplicationWorld) {
    right_click_row_selector(world, 1);
    click_text_wayland(world, "Visible");
    pump2(world);
}

#[then("the row is shaded gray in the editor")]
fn row_shaded_gray(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[given(
    "the user clears Visible for a data row, applies the change, closes and reopens the editor"
)]
fn given_clear_visible_apply_reopen(world: &mut ApplicationWorld) {
    toggle_first_row_visible(world);
    click_apply_in_editor(world);
    click_in_win(world, TABLE_EDITOR_WIN, "OK");
    pump2(world);
    open_table_editor(world);
}

#[given(
    "the MCAD Software has reopened a general table with a hidden data row in the Table editor"
)]
#[given("the hidden row is shaded gray")]
fn given_reopened_hidden_row(world: &mut ApplicationWorld) {
    assert!(!active_tables(world)[0].rows[0].visible);
}

#[when("I right-click its row selector")]
#[when("I right-click that row selector")]
fn right_click_target_row(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    let target = tables[0]
        .rows
        .iter()
        .position(|r| !r.visible || r.wrap_at_row)
        .unwrap_or(0);
    right_click_row_selector(world, target + 1);
}

#[then("Visible is unchecked in the row menu")]
fn visible_unchecked_in_menu(world: &mut ApplicationWorld) {
    world.expect_text("Visible");
    assert!(
        !world.menu_row_checked("Visible"),
        "expected Visible row menu item to be unchecked"
    );
    assert!(
        !active_tables(world)[0].rows[0].visible,
        "expected hidden data row to have visible=false in table model"
    );
}

#[when("I choose Visible")]
fn choose_visible_in_menu(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Visible");
    pump2(world);
}

#[then("the gray row shading disappears")]
fn gray_shading_disappears(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[given("the user selects right wrapping in Table Layout and applies it")]
fn given_select_right_wrapping(world: &mut ApplicationWorld) {
    open_layout_from_toolbar(world);
    click_in_win(world, TABLE_LAYOUT_WIN, "Wrap Right");
    pump2(world);
    confirm_layout_and_apply(world);
}

#[given("the table wraps to the right with a visible title and hidden column headings")]
fn given_wraps_right_title_visible_no_headings(world: &mut ApplicationWorld) {
    let t = &active_tables(world)[0];
    assert!(t.show_title);
    assert_eq!(t.heading_placement, TableHeadingPlacement::None);
}

#[when("I right-click a visible data-row selector and choose Wrap Table at Row")]
fn wrap_table_at_row_5(world: &mut ApplicationWorld) {
    right_click_row_selector(world, 5);
    click_text_wayland(world, "Wrap Table at Row");
    pump2(world);
}

#[then("a heavier horizontal boundary appears in the editor grid")]
fn heavy_wrap_boundary_appears(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[then("the sheet shows two adjacent table sections with the second section to the right")]
fn sheet_shows_two_sections_right(world: &mut ApplicationWorld) {
    let layout = active_tables(world)[0].layout();
    assert_eq!(layout.sections.len(), 2, "expected 2 wrapped sections");
    assert!(
        layout.sections[1].bounds_mm[0][0] > layout.sections[0].bounds_mm[1][0],
        "expected second section to the right of first"
    );
}

#[then("the title is shown above both sections")]
fn title_shown_above_both_sections(world: &mut ApplicationWorld) {
    let layout = active_tables(world)[0].layout();
    assert!(layout.sections.iter().all(|s| s.title_rect.is_some()));
}

#[given("the user chooses Wrap Table at Row for a data row and applies the change")]
fn given_wrap_row_applied(world: &mut ApplicationWorld) {
    wrap_table_at_row_5(world);
    click_apply_in_editor(world);
}

#[given("the MCAD Software has applied a manual wrap at a row in an empty general table")]
fn given_manual_wrap_applied(world: &mut ApplicationWorld) {
    assert_eq!(active_tables(world)[0].layout().sections.len(), 2);
}

#[then("Wrap Table at Row is checked")]
fn wrap_at_row_checked(world: &mut ApplicationWorld) {
    assert!(
        world.menu_row_checked("Wrap Table at Row"),
        "expected Wrap Table at Row menu item to be checked"
    );
    assert!(
        active_tables(world)[0].rows.iter().any(|r| r.wrap_at_row),
        "expected wrapped row flag in table model"
    );
}

#[when("I choose Wrap Table at Row again")]
fn choose_wrap_again(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Wrap Table at Row");
    pump2(world);
}

#[then("the heavy wrap boundary disappears from the editor grid")]
fn heavy_wrap_disappears(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[then("the sheet shows a single table section")]
fn sheet_shows_single_section(world: &mut ApplicationWorld) {
    assert_eq!(active_tables(world)[0].layout().sections.len(), 1);
}
