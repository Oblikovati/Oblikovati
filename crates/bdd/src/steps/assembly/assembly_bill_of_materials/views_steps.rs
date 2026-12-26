// SPDX-License-Identifier: GPL-2.0-only
//! Structured and Parts Only view enabling and View Properties steps for `assembly-bill-of-materials` (#4302).

use super::{
    choose, enable_view, grid, leave_dialog, open_bom_window, open_tab_menu, open_view_properties,
    select_tab,
};
use crate::{
    steps::{
        assembly::{
            assembly_in_place_component::{CREATE_DIALOG, confirm_component},
            helpers::click_widget_live,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ITEMS: [&str; 3] = ["1", "2", "3"];

#[given("the user opens Bill of Materials and disables Structured if it is enabled")]
fn open_and_disable_structured(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view(world, "Structured", false);
}

#[given("Structured is labeled Disabled")]
fn structured_labeled_disabled(world: &mut BddWorld) {
    expect::label_shown(world, "Structured (Disabled)");
}

#[when("I select Structured")]
fn select_structured(world: &mut BddWorld) {
    // The export dialog has a list with the same names as the tabs.
    if world.find_widget("View to Export").is_ok() {
        return choose(world, "View to Export", "Structured");
    }
    select_tab(world, "Structured");
}

#[then("the table body is blank and its column headers remain visible")]
fn table_body_blank_headers_visible(world: &mut BddWorld) {
    for name in ["Item", "Part Number", "QTY"] {
        grid::assert_column(world, name, &[]);
    }
}

#[when("I right-click the Structured tab")]
fn right_click_structured_tab(world: &mut BddWorld) {
    open_tab_menu(world, "Structured");
}

#[then("the menu offers Enable BOM View, Disable BOM View and View Properties")]
fn tab_menu_offers_view_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Enable BOM View", "Disable BOM View", "View Properties"],
    );
}

#[then("Disable BOM View is checked")]
fn disable_bom_view_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Disable BOM View"], true);
}

#[when("I choose Enable BOM View")]
fn choose_enable_bom_view(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Enable BOM View");
}

#[then("Structured no longer displays Disabled")]
fn structured_no_longer_disabled(world: &mut BddWorld) {
    expect::label_shown(world, "Structured");
}

#[then("the table shows component rows with numbered Item values")]
#[then("its table shows numbered component rows")]
#[given("visible items are numbered 1, 2 and 3")]
#[given("its visible item numbers are 1, 2 and 3")]
#[then("the existing visible item numbers still display 1, 2 and 3")]
#[then("the visible item numbers remain 1, 2 and 3")]
#[then("the table remains open with the visible item numbers unchanged")]
#[then("the Structured table remains populated")]
fn table_shows_numbered_items(world: &mut BddWorld) {
    grid::assert_column(world, "Item", &ITEMS);
    grid::assert_column(world, "Part Number", &super::PART_NUMBERS);
}

#[given(
    "the user opens Bill of Materials, enables Structured, and sets Level to First Level and Min. Digits to 1"
)]
fn setup_structured_first_level(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view(world, "Structured", true);
    select_tab(world, "Structured");
    open_view_properties(world, "Structured");
    choose(world, "Level", "First Level");
    choose(world, "Min. Digits", "1");
    leave_dialog(world, "Structured Properties", "OK");
}

#[given(
    "the Bill of Materials window has Structured enabled with Level First Level and Min. Digits 1"
)]
fn verify_structured_enabled_first_level(world: &mut BddWorld) {
    expect::widget_checked(world, &["Structured"], true);
    open_view_properties(world, "Structured");
    structured_props_shows_first_level(world);
    leave_dialog(world, "Structured Properties", "Cancel");
}

#[when("I open View Properties from the Structured tab menu")]
fn open_structured_view_properties(world: &mut BddWorld) {
    open_view_properties(world, "Structured");
}

#[then("the Structured Properties dialog shows Level First Level and Min. Digits 1")]
fn structured_props_shows_first_level(world: &mut BddWorld) {
    expect::field_value(world, "Level", "First Level");
    expect::field_value(world, "Min. Digits", "1");
}

#[when("I open Level")]
fn open_structured_level_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Level");
}

#[then("it offers First Level and All Levels")]
fn level_offers_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["First Level", "All Levels"]);
}

#[when("I choose All Levels")]
fn choose_all_levels(world: &mut BddWorld) {
    let _ = click_widget_live(world, "All Levels");
}

#[then("a Delimiter control replaces Min. Digits")]
fn delimiter_replaces_min_digits(world: &mut BddWorld) {
    expect::field_value(world, "Level", "All Levels");
    expect::field_enabled(world, "Delimiter", true);
    expect::text_absent(world, &["Min. Digits"]);
}

#[then("the delimiter displays a period")]
fn delimiter_displays_period(world: &mut BddWorld) {
    expect::field_value(world, "Delimiter", ".");
}

#[when("I confirm the dialog")]
fn confirm_active_bom_dialog(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some(CREATE_DIALOG) {
        return confirm_component(world);
    }
    leave_dialog(world, "Structured Properties", "OK");
}

#[given("the user opens Bill of Materials and disables Parts Only if it is enabled")]
fn open_and_disable_parts_only(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view(world, "Parts Only", false);
}

#[given("Parts Only is labeled Disabled")]
fn parts_only_labeled_disabled(world: &mut BddWorld) {
    expect::label_shown(world, "Parts Only (Disabled)");
}

#[when("I select Parts Only")]
fn select_parts_only(world: &mut BddWorld) {
    select_tab(world, "Parts Only");
}

#[when("I open the Parts Only tab context menu")]
fn open_parts_only_context_menu(world: &mut BddWorld) {
    open_tab_menu(world, "Parts Only");
}

#[then("Disable BOM View is checked and Enable BOM View is available")]
fn parts_only_menu_disabled_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Disable BOM View"], true);
    expect::widget_checked(world, &["Enable BOM View"], false);
    expect::widget_enabled(world, &["Enable BOM View"], true);
}

#[then("Parts Only no longer displays Disabled")]
fn parts_only_no_longer_disabled(world: &mut BddWorld) {
    expect::label_shown(world, "Parts Only");
}

#[given(
    "the user opens Bill of Materials, enables Parts Only, configures Numeric numbering with Min. Digits 1 and renumbers its rows from 1 with increment 1"
)]
fn setup_parts_only_numeric(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view(world, "Parts Only", true);
    select_tab(world, "Parts Only");
    open_view_properties(world, "Parts Only");
    choose(world, "Numbering", "Numeric");
    choose(world, "Min. Digits", "1");
    leave_dialog(world, "Parts Only Properties", "OK");
    super::actions_steps::renumber_from_one(world);
}

#[given(
    "the Bill of Materials window has Parts Only enabled with Numeric numbering and Min. Digits 1"
)]
#[given("Parts Only has Numeric numbering with Min. Digits 1")]
fn verify_parts_only_numeric(world: &mut BddWorld) {
    expect::widget_checked(world, &["Parts Only"], true);
    open_view_properties(world, "Parts Only");
    parts_only_props_numeric(world);
    leave_dialog(world, "Parts Only Properties", "Cancel");
}

#[when("I open View Properties from the Parts Only tab menu")]
#[when("I reopen Parts Only View Properties")]
fn open_parts_only_view_properties(world: &mut BddWorld) {
    open_view_properties(world, "Parts Only");
}

#[then("Numbering displays Numeric and Min. Digits displays 1")]
fn parts_only_props_numeric(world: &mut BddWorld) {
    expect::field_value(world, "Numbering", "Numeric");
    expect::field_value(world, "Min. Digits", "1");
}

#[when("I open Numbering")]
fn open_numbering_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Numbering");
}

#[then("it offers Numeric and Alpha")]
fn numbering_offers_numeric_and_alpha(world: &mut BddWorld) {
    expect::text_shown(world, &["Numeric", "Alpha"]);
}

#[when("I choose Alpha")]
fn choose_alpha(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Alpha");
}

#[then("Case replaces Min. Digits and initially displays Upper")]
fn case_replaces_min_digits(world: &mut BddWorld) {
    expect::field_value(world, "Case", "Upper");
    expect::text_absent(world, &["Min. Digits"]);
}

#[when("I open Case")]
fn open_case_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Case");
}

#[then("it offers Upper and Lower")]
fn case_offers_upper_and_lower(world: &mut BddWorld) {
    expect::text_shown(world, &["Upper", "Lower"]);
}

#[when("I choose Lower and confirm the dialog")]
fn choose_lower_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Lower");
    leave_dialog(world, "Parts Only Properties", "OK");
}

#[then("Numbering displays Alpha and Case displays Lower")]
fn parts_only_props_alpha_lower(world: &mut BddWorld) {
    expect::field_value(world, "Numbering", "Alpha");
    expect::field_value(world, "Case", "Lower");
}
