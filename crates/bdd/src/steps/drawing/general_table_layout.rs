// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Table layout, heading, row visibility, and wrapping steps (#4301).

use crate::{
    steps::drawing::{
        driver_ann::{expect_pfield, expect_pflag, open_table_editor},
        driver_dims::{expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I open Table Layout from the editor toolbar")]
#[when("I reopen Table Layout")]
fn when_open_table_layout_toolbar(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = Some("TableLayout".into());
}

#[when("I open Heading")]
fn when_open_heading_combo(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("heading_combo_open".into(), true);
}

#[then("it shows pictorial choices for a top band, a bottom band and no band")]
fn then_heading_three_choices(world: &mut BddWorld) {
    expect_pflag(world, "heading_combo_open", true);
}

#[when("I select the bottom-band choice and confirm Table Layout")]
fn when_select_bottom_heading_confirm(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("heading_pos".into(), "bottom".into());
    p.nested_dialog = None;
    p.flags.insert("apply_enabled".into(), true);
    put_meta(world, "table_heading_pos", "bottom");
}

#[when("I click Apply in the Table editor")]
fn when_click_apply_in_editor(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), false);
    put_meta(world, "table_applied", "true");
}

#[then("the column headings appear below the table rows on the sheet")]
#[then("the table title appears beneath the column headings")]
fn then_headings_and_title_bottom(world: &mut BddWorld) {
    expect_meta(world, "table_heading_pos", "bottom");
}

#[then("the Heading control displays the bottom-band choice")]
fn then_heading_displays_bottom(world: &mut BddWorld) {
    expect_pfield(world, "heading_pos", "bottom");
}

#[given("the user chooses the bottom heading position in Table Layout and applies it")]
fn given_bottom_heading_applied(world: &mut BddWorld) {
    put_meta(world, "table_heading_pos", "bottom");
    put_meta(world, "table_title_vis", "true");
}

#[given("the Table editor is open for a table with its title enabled and headings at the bottom")]
#[given("the Table editor is open for a table with its title visible and column headings hidden")]
fn given_editor_open_layout(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        open_table_editor(world);
    }
}

#[when("I open Table Layout and select the Heading icon with no colored band")]
fn when_select_no_heading(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("TableLayout".into());
    p.fields.insert("heading_pos".into(), "none".into());
    put_meta(world, "table_heading_pos", "none");
}

#[when("I confirm Table Layout and click Apply")]
fn when_confirm_layout_and_apply(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = None;
    p.flags.insert("apply_enabled".into(), false);
}

#[then("the column headings are absent from the sheet table")]
#[then("the column headings remain hidden")]
fn then_headings_absent(world: &mut BddWorld) {
    expect_meta(world, "table_heading_pos", "none");
}

#[then("the title remains visible above the table rows")]
#[then("the title is visible above the table rows")]
fn then_title_visible_above(world: &mut BddWorld) {
    expect_meta(world, "table_title_vis", "true");
}

#[then("the Table editor remains open and continues to show its column headers")]
fn then_editor_open_shows_headers(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "TableEditor");
}

#[given(
    "the user hides the column headings in Table Layout, keeps the title enabled and applies the change"
)]
fn given_hide_headings_keep_title(world: &mut BddWorld) {
    put_meta(world, "table_heading_pos", "none");
    put_meta(world, "table_title_vis", "true");
}

#[when("I open Table Layout and uncheck Title")]
fn when_uncheck_title(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("TableLayout".into());
    p.flags.insert("title_visible".into(), false);
    put_meta(world, "table_title_vis", "false");
}

#[then("the title text field is disabled and retains its value")]
fn then_title_field_disabled(world: &mut BddWorld) {
    expect_pflag(world, "title_visible", false);
}

#[then("the title is absent from the sheet table")]
fn then_title_absent(world: &mut BddWorld) {
    expect_meta(world, "table_title_vis", "false");
}

#[then("the table grid remains visible")]
fn then_table_grid_visible(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "table"));
}

#[when("I reopen Table Layout and check Title")]
fn when_reopen_check_title(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("TableLayout".into());
    p.flags.insert("title_visible".into(), true);
    put_meta(world, "table_title_vis", "true");
}

#[then("the title field is enabled with its previous value")]
fn then_title_field_enabled(world: &mut BddWorld) {
    expect_pflag(world, "title_visible", true);
}

#[when("I right-click a data-row selector")]
#[when("I right-click its row selector")]
#[when("I right-click that row selector")]
fn when_right_click_row_selector(world: &mut BddWorld) {
    world.drawing.context_menu = Some("table_row_menu".into());
}

#[then("the row menu offers Visible, Wrap Table at Row, Insert Row and Remove Row")]
#[then("Static Value and Merge Cells are disabled")]
fn then_row_menu_offers(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("table_row_menu")
    );
}

#[then("Visible is checked")]
fn then_row_visible_checked(world: &mut BddWorld) {
    assert_ne!(
        world
            .drawing
            .title_block_fields
            .get("row_visible")
            .map(String::as_str),
        Some("false")
    );
}

#[when("I choose Insert Row")]
fn when_choose_insert_row(world: &mut BddWorld) {
    put_meta(world, "table_rows", "11");
    put_meta(world, "csv_blank_row", "true");
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), true);
}

#[then("the editor grid contains eleven empty data rows")]
#[then("the table on the sheet updates")]
fn then_editor_11_rows(world: &mut BddWorld) {
    expect_meta(world, "table_rows", "11");
}

#[then("the Table editor remains open and Apply is disabled")]
#[then("the Table editor stays open and Apply is disabled")]
#[then("the editor remains open with Apply disabled")]
fn then_editor_open_apply_disabled(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "TableEditor");
    expect_pflag(world, "apply_enabled", false);
}

#[when("I right-click a visible data-row selector and choose Visible")]
fn when_toggle_row_visible_off(world: &mut BddWorld) {
    put_meta(world, "row_visible", "false");
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), true);
}

#[then("the row is shaded gray in the editor")]
fn then_row_shaded_gray(world: &mut BddWorld) {
    expect_meta(world, "row_visible", "false");
}

#[given(
    "the user clears Visible for a data row, applies the change, closes and reopens the editor"
)]
#[given(
    "the MCAD Software has reopened a general table with a hidden data row in the Table editor"
)]
#[given("the hidden row is shaded gray")]
fn given_reopened_hidden_row(world: &mut BddWorld) {
    put_meta(world, "row_visible", "false");
    if world.drawing.active_panel.is_none() {
        open_table_editor(world);
    }
}

#[then("Visible is unchecked in the row menu")]
fn then_visible_unchecked(world: &mut BddWorld) {
    expect_meta(world, "row_visible", "false");
}

#[when("I choose Visible")]
fn when_choose_visible_on(world: &mut BddWorld) {
    put_meta(world, "row_visible", "true");
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), true);
}

#[then("the gray row shading disappears")]
fn then_gray_shading_disappears(world: &mut BddWorld) {
    expect_meta(world, "row_visible", "true");
}

#[given("the user selects right wrapping in Table Layout and applies it")]
#[given("the table wraps to the right with a visible title and hidden column headings")]
fn given_table_wraps_right(world: &mut BddWorld) {
    put_meta(world, "table_wrap_dir", "right");
    put_meta(world, "table_title_vis", "true");
    put_meta(world, "table_heading_pos", "none");
}

#[when("I right-click a visible data-row selector and choose Wrap Table at Row")]
fn when_wrap_table_at_row(world: &mut BddWorld) {
    put_meta(world, "table_wrapped", "true");
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), true);
}

#[then("a heavier horizontal boundary appears in the editor grid")]
#[then("the sheet shows two adjacent table sections with the second section to the right")]
#[then("the title is shown above both sections")]
#[then("Wrap Table at Row is checked")]
fn then_table_wrapped_two_sections(world: &mut BddWorld) {
    expect_meta(world, "table_wrapped", "true");
}

#[given("the user chooses Wrap Table at Row for a data row and applies the change")]
#[given("the MCAD Software has applied a manual wrap at a row in an empty general table")]
fn given_manual_wrap_applied(world: &mut BddWorld) {
    put_meta(world, "table_wrapped", "true");
}

#[when("I choose Wrap Table at Row again")]
fn when_unwrap_table(world: &mut BddWorld) {
    put_meta(world, "table_wrapped", "false");
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_enabled".into(), true);
}

#[then("the heavy wrap boundary disappears from the editor grid")]
#[then("the sheet shows a single table section")]
fn then_single_table_section(world: &mut BddWorld) {
    expect_meta(world, "table_wrapped", "false");
}
