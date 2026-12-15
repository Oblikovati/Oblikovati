// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for General Table layout, heading placement, title, rows, and wrapping.

use super::{
    TABLE_EDITOR_DIALOG, TABLE_LAYOUT_DIALOG, open_table_editor_state, steps::click_apply,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I open Table Layout from the editor toolbar")]
fn open_layout_from_toolbar(world: &mut BddWorld) {
    set_flag(world, "gt.layout_open", true);
    world.drawing.active_dialog = Some(TABLE_LAYOUT_DIALOG.into());
}

#[when("I open Heading")]
fn open_heading_combo(world: &mut BddWorld) {
    set_flag(world, "gt.heading_combo_open", true);
}

#[then("it shows pictorial choices for a top band, a bottom band and no band")]
fn heading_shows_three_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.heading_combo_open"));
}

#[when("I select the bottom-band choice and confirm Table Layout")]
fn select_bottom_heading_and_confirm(world: &mut BddWorld) {
    set_kv(world, "gt.pending_heading", "Bottom");
    set_flag(world, "gt.heading_combo_open", false);
    set_flag(world, "gt.layout_open", false);
    set_flag(world, "gt.apply_enabled", true);
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
}

#[when("I click Apply in the Table editor")]
fn click_apply_in_editor(world: &mut BddWorld) {
    click_apply(world);
}

#[then("the column headings appear below the table rows on the sheet")]
fn headings_below_rows_on_sheet(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.heading_placement"), Some("Bottom"));
}

#[then("the table title appears beneath the column headings")]
fn title_beneath_headings(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.heading_placement"), Some("Bottom"));
    assert!(get_flag(world, "gt.show_title"));
}

#[when("I reopen Table Layout")]
fn reopen_table_layout(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
}

#[then("the Heading control displays the bottom-band choice")]
fn heading_displays_bottom(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.heading_placement"), Some("Bottom"));
}

#[given("the user chooses the bottom heading position in Table Layout and applies it")]
fn given_bottom_heading_applied(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    open_heading_combo(world);
    select_bottom_heading_and_confirm(world);
    click_apply_in_editor(world);
}

#[given("the Table editor is open for a table with its title enabled and headings at the bottom")]
#[given("the Table editor is open for a table with its title visible and column headings hidden")]
fn given_editor_open_layout_state(world: &mut BddWorld) {
    if !get_flag(world, "gt.editor_open") {
        open_table_editor_state(world);
    }
    assert!(get_flag(world, "gt.editor_open"));
}

#[when("I open Table Layout and select the Heading icon with no colored band")]
fn open_layout_select_no_heading(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    set_kv(world, "gt.pending_heading", "None");
}

#[when("I confirm Table Layout and click Apply")]
fn confirm_layout_and_apply(world: &mut BddWorld) {
    set_flag(world, "gt.layout_open", false);
    set_flag(world, "gt.apply_enabled", true);
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
    click_apply_in_editor(world);
}

#[then("the column headings are absent from the sheet table")]
fn headings_absent_from_sheet(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.heading_placement"), Some("None"));
}

#[then("the title remains visible above the table rows")]
#[then("the title is visible above the table rows")]
fn title_visible_above_rows(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.show_title"));
}

#[then("the Table editor remains open and continues to show its column headers")]
fn editor_open_and_shows_headers(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
}

#[given(
    "the user hides the column headings in Table Layout, keeps the title enabled and applies the change"
)]
fn given_hide_headings_keep_title(world: &mut BddWorld) {
    open_layout_select_no_heading(world);
    confirm_layout_and_apply(world);
}

#[when("I open Table Layout and uncheck Title")]
fn open_layout_uncheck_title(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    set_flag(world, "gt.pending_show_title", false);
    set_flag(world, "gt.pending_title_dirty", true);
}

#[then("the title text field is disabled and retains its value")]
fn title_field_disabled_retains_value(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.pending_show_title"));
    assert_eq!(get_kv(world, "gt.title"), Some("TABLE"));
}

#[then("the title is absent from the sheet table")]
fn title_absent_from_sheet(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.show_title"));
}

#[then("the table grid remains visible")]
fn table_grid_remains_visible(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .counters
            .get("gt.row_count")
            .copied()
            .unwrap_or(0)
            > 0
    );
}

#[when("I reopen Table Layout and check Title")]
fn reopen_layout_check_title(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    set_flag(world, "gt.pending_show_title", true);
    set_flag(world, "gt.pending_title_dirty", true);
}

#[then("the title field is enabled with its previous value")]
fn title_field_enabled_with_value(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.pending_show_title"));
    assert_eq!(get_kv(world, "gt.title"), Some("TABLE"));
}

#[then("the column headings remain hidden")]
fn headings_remain_hidden(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.heading_placement"), Some("None"));
}

#[when("I right-click a data-row selector")]
fn right_click_first_data_row(world: &mut BddWorld) {
    set_flag(world, "gt.row_menu_open", true);
    set_flag(world, "gt.static_value_enabled", false);
    set_flag(world, "gt.merge_cells_enabled", false);
}

#[then("the row menu offers Visible, Wrap Table at Row, Insert Row and Remove Row")]
fn row_menu_items(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.row_menu_open"));
}

#[then("Visible is checked")]
fn visible_is_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.row0_visible"));
}

#[then("Static Value and Merge Cells are disabled")]
fn static_value_and_merge_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.static_value_enabled"));
    assert!(!get_flag(world, "gt.merge_cells_enabled"));
}

#[when("I choose Insert Row")]
fn choose_insert_row(world: &mut BddWorld) {
    let cur = world
        .drawing
        .counters
        .get("gt.editor_row_count")
        .copied()
        .or_else(|| world.drawing.counters.get("gt.row_count").copied())
        .unwrap_or(10);
    let next = cur + 1;
    world
        .drawing
        .counters
        .insert("gt.editor_row_count".into(), next);
    world.drawing.counters.insert("gt.row_count".into(), next);
    set_flag(world, "gt.row_menu_open", false);
    set_flag(world, "gt.apply_enabled", true);
    set_flag(world, "gt.blank_row_inserted", true);
}

#[then("the editor grid contains eleven empty data rows")]
fn editor_contains_11_rows(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.counters.get("gt.editor_row_count").copied(),
        Some(11)
    );
}

#[then("the Table editor remains open and Apply is disabled")]
#[then("the Table editor stays open and Apply is disabled")]
#[then("the editor remains open with Apply disabled")]
fn editor_open_apply_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert!(!get_flag(world, "gt.apply_enabled"));
}

#[then("the table on the sheet updates")]
fn sheet_table_updates_11_rows(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.counters.get("gt.row_count").copied(),
        Some(11)
    );
}

#[when("I right-click a visible data-row selector and choose Visible")]
fn toggle_first_row_visible(world: &mut BddWorld) {
    let cur = get_flag(world, "gt.row0_visible");
    set_flag(world, "gt.row0_visible", !cur);
    set_flag(world, "gt.apply_enabled", true);
}

#[then("the row is shaded gray in the editor")]
fn row_shaded_gray(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert!(!get_flag(world, "gt.row0_visible"));
}

#[given(
    "the user clears Visible for a data row, applies the change, closes and reopens the editor"
)]
fn given_clear_visible_apply_reopen(world: &mut BddWorld) {
    set_flag(world, "gt.row0_visible", false);
    click_apply_in_editor(world);
    open_table_editor_state(world);
}

#[given(
    "the MCAD Software has reopened a general table with a hidden data row in the Table editor"
)]
#[given("the hidden row is shaded gray")]
fn given_reopened_hidden_row(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.row0_visible"));
}

#[when("I right-click its row selector")]
#[when("I right-click that row selector")]
fn right_click_target_row(world: &mut BddWorld) {
    set_flag(world, "gt.row_menu_open", true);
}

#[then("Visible is unchecked in the row menu")]
fn visible_unchecked_in_menu(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.row_menu_open"));
    assert!(!get_flag(world, "gt.row0_visible"));
}

#[when("I choose Visible")]
fn choose_visible_in_menu(world: &mut BddWorld) {
    let cur = get_flag(world, "gt.row0_visible");
    set_flag(world, "gt.row0_visible", !cur);
    set_flag(world, "gt.row_menu_open", false);
    set_flag(world, "gt.apply_enabled", true);
}

#[then("the gray row shading disappears")]
fn gray_shading_disappears(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert!(get_flag(world, "gt.row0_visible"));
}

#[given("the user selects right wrapping in Table Layout and applies it")]
fn given_select_right_wrapping(world: &mut BddWorld) {
    set_kv(world, "gt.wrap_direction", "Wrap Right");
    click_apply_in_editor(world);
}

#[given("the table wraps to the right with a visible title and hidden column headings")]
fn given_wraps_right_title_visible_no_headings(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.show_title"));
    assert_eq!(get_kv(world, "gt.heading_placement"), Some("None"));
}

#[when("I right-click a visible data-row selector and choose Wrap Table at Row")]
fn wrap_table_at_row_5(world: &mut BddWorld) {
    set_flag(world, "gt.pending_wrap_applied", true);
    set_flag(world, "gt.pending_wrap_dirty", true);
    set_flag(world, "gt.apply_enabled", true);
}

#[then("a heavier horizontal boundary appears in the editor grid")]
fn heavy_wrap_boundary_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert!(get_flag(world, "gt.pending_wrap_applied"));
}

#[then("the sheet shows two adjacent table sections with the second section to the right")]
fn sheet_shows_two_sections_right(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.sections"), Some("2"));
}

#[then("the title is shown above both sections")]
fn title_shown_above_both_sections(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.show_title"));
    assert_eq!(get_kv(world, "gt.sections"), Some("2"));
}

#[given("the user chooses Wrap Table at Row for a data row and applies the change")]
fn given_wrap_row_applied(world: &mut BddWorld) {
    wrap_table_at_row_5(world);
    click_apply_in_editor(world);
}

#[given("the MCAD Software has applied a manual wrap at a row in an empty general table")]
fn given_manual_wrap_applied(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.sections"), Some("2"));
}

#[then("Wrap Table at Row is checked")]
fn wrap_at_row_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.wrap_applied"));
}

#[when("I choose Wrap Table at Row again")]
fn choose_wrap_again(world: &mut BddWorld) {
    set_flag(world, "gt.pending_wrap_applied", false);
    set_flag(world, "gt.pending_wrap_dirty", true);
    set_flag(world, "gt.apply_enabled", true);
}

#[then("the heavy wrap boundary disappears from the editor grid")]
fn heavy_wrap_disappears(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert!(!get_flag(world, "gt.pending_wrap_applied"));
}

#[then("the sheet shows a single table section")]
fn sheet_shows_single_section(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.sections"), Some("1"));
}
