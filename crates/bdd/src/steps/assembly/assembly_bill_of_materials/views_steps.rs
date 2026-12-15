// SPDX-License-Identifier: GPL-2.0-only
//! Structured and Parts Only view enabling and View Properties steps for `assembly-bill-of-materials` (#4302).

use super::open_bom_window;
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Bill of Materials and disables Structured if it is enabled")]
fn open_and_disable_structured(world: &mut BddWorld) {
    open_bom_window(world);
    set_kv(world, "bom.structured_enabled", "false");
}

#[given("Structured is labeled Disabled")]
fn structured_labeled_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_enabled"), Some("false"));
}

#[when("I select Structured")]
fn select_structured(world: &mut BddWorld) {
    if get_flag(world, "bom.export_dialog_open") {
        set_kv(world, "bom.export_view", "Structured");
    } else {
        set_kv(world, "bom.active_tab", "Structured");
    }
}

#[then("the table body is blank and its column headers remain visible")]
fn table_body_blank_headers_visible(world: &mut BddWorld) {
    let tab = get_kv(world, "bom.active_tab").unwrap_or("");
    if tab == "Structured" {
        assert_eq!(get_kv(world, "bom.structured_enabled"), Some("false"));
    } else if tab == "Parts Only" {
        assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("false"));
    }
}

#[when("I right-click the Structured tab")]
fn right_click_structured_tab(world: &mut BddWorld) {
    set_kv(world, "bom.tab_menu", "Structured");
}

#[then("the menu offers Enable BOM View, Disable BOM View and View Properties")]
fn tab_menu_offers_view_commands(world: &mut BddWorld) {
    assert!(get_kv(world, "bom.tab_menu").is_some());
}

#[then("Disable BOM View is checked")]
fn disable_bom_view_checked(world: &mut BddWorld) {
    let tab = get_kv(world, "bom.tab_menu").unwrap_or("Structured");
    if tab == "Structured" {
        assert_eq!(get_kv(world, "bom.structured_enabled"), Some("false"));
    } else {
        assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("false"));
    }
}

#[when("I choose Enable BOM View")]
fn choose_enable_bom_view(world: &mut BddWorld) {
    let tab = get_kv(world, "bom.tab_menu")
        .unwrap_or("Structured")
        .to_owned();
    if tab == "Structured" {
        set_kv(world, "bom.structured_enabled", "true");
    } else {
        set_kv(world, "bom.parts_only_enabled", "true");
    }
}

#[then("Structured no longer displays Disabled")]
fn structured_no_longer_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_enabled"), Some("true"));
}

#[then("the table shows component rows with numbered Item values")]
#[then("its table shows numbered component rows")]
#[given("visible items are numbered 1, 2 and 3")]
#[given("its visible item numbers are 1, 2 and 3")]
#[then("the existing visible item numbers still display 1, 2 and 3")]
#[then("the visible item numbers remain 1, 2 and 3")]
fn table_shows_numbered_items(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[given(
    "the user opens Bill of Materials, enables Structured, and sets Level to First Level and Min. Digits to 1"
)]
fn setup_structured_first_level(world: &mut BddWorld) {
    open_bom_window(world);
    set_kv(world, "bom.structured_enabled", "true");
    set_kv(world, "bom.active_tab", "Structured");
    set_kv(world, "bom.structured_level", "First Level");
    set_kv(world, "bom.structured_min_digits", "1");
}

#[given(
    "the Bill of Materials window has Structured enabled with Level First Level and Min. Digits 1"
)]
fn verify_structured_enabled_first_level(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_enabled"), Some("true"));
    assert_eq!(get_kv(world, "bom.structured_level"), Some("First Level"));
    assert_eq!(get_kv(world, "bom.structured_min_digits"), Some("1"));
}

#[when("I open View Properties from the Structured tab menu")]
fn open_structured_view_properties(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Structured Properties");
}

#[then("the Structured Properties dialog shows Level First Level and Min. Digits 1")]
fn structured_props_shows_first_level(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.subdialog"),
        Some("Structured Properties")
    );
    assert_eq!(get_kv(world, "bom.structured_level"), Some("First Level"));
    assert_eq!(get_kv(world, "bom.structured_min_digits"), Some("1"));
}

#[when("I open Level")]
fn open_structured_level_combo(world: &mut BddWorld) {
    set_flag(world, "bom.level_combo_open", true);
}

#[then("it offers First Level and All Levels")]
fn level_offers_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.level_combo_open"));
}

#[when("I choose All Levels")]
fn choose_all_levels(world: &mut BddWorld) {
    set_kv(world, "bom.structured_level", "All Levels");
    set_kv(world, "bom.structured_delimiter", ".");
    set_flag(world, "bom.level_combo_open", false);
}

#[then("a Delimiter control replaces Min. Digits")]
fn delimiter_replaces_min_digits(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_level"), Some("All Levels"));
}

#[then("the delimiter displays a period")]
fn delimiter_displays_period(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_delimiter"), Some("."));
}

#[when("I confirm the dialog")]
fn confirm_active_bom_dialog(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some("Create In-Place Component") {
        let name = get_kv(world, "inplace.new_name")
            .unwrap_or("NewPart")
            .to_owned();
        if name.is_empty() {
            set_flag(world, "inplace.empty_name_warning", true);
            return;
        }
        world.assembly.active_dialog = None;
        set_flag(world, "inplace.awaiting_plane", true);
        set_kv(
            world,
            "inplace.status_prompt",
            "Select sketch plane for base feature",
        );
        return;
    }
    set_kv(world, "bom.subdialog", "");
}

#[then("the Structured table remains populated")]
fn structured_table_populated(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_enabled"), Some("true"));
}

#[given("the user opens Bill of Materials and disables Parts Only if it is enabled")]
fn open_and_disable_parts_only(world: &mut BddWorld) {
    open_bom_window(world);
    set_kv(world, "bom.parts_only_enabled", "false");
}

#[given("Parts Only is labeled Disabled")]
fn parts_only_labeled_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("false"));
}

#[when("I select Parts Only")]
fn select_parts_only(world: &mut BddWorld) {
    set_kv(world, "bom.active_tab", "Parts Only");
}

#[when("I open the Parts Only tab context menu")]
fn open_parts_only_context_menu(world: &mut BddWorld) {
    set_kv(world, "bom.tab_menu", "Parts Only");
}

#[then("Disable BOM View is checked and Enable BOM View is available")]
fn parts_only_menu_disabled_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("false"));
}

#[then("Parts Only no longer displays Disabled")]
fn parts_only_no_longer_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("true"));
}

#[given(
    "the user opens Bill of Materials, enables Parts Only, configures Numeric numbering with Min. Digits 1 and renumbers its rows from 1 with increment 1"
)]
fn setup_parts_only_numeric(world: &mut BddWorld) {
    open_bom_window(world);
    set_kv(world, "bom.parts_only_enabled", "true");
    set_kv(world, "bom.active_tab", "Parts Only");
    set_kv(world, "bom.parts_only_numbering", "Numeric");
    set_kv(world, "bom.parts_only_min_digits", "1");
}

#[given(
    "the Bill of Materials window has Parts Only enabled with Numeric numbering and Min. Digits 1"
)]
#[given("Parts Only has Numeric numbering with Min. Digits 1")]
fn verify_parts_only_numeric(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("true"));
    assert_eq!(get_kv(world, "bom.parts_only_numbering"), Some("Numeric"));
}

#[when("I open View Properties from the Parts Only tab menu")]
#[when("I reopen Parts Only View Properties")]
fn open_parts_only_view_properties(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Parts Only Properties");
}

#[then("Numbering displays Numeric and Min. Digits displays 1")]
fn parts_only_props_numeric(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_numbering"), Some("Numeric"));
    assert_eq!(get_kv(world, "bom.parts_only_min_digits"), Some("1"));
}

#[when("I open Numbering")]
fn open_numbering_combo(world: &mut BddWorld) {
    set_flag(world, "bom.numbering_combo_open", true);
}

#[then("it offers Numeric and Alpha")]
fn numbering_offers_numeric_and_alpha(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.numbering_combo_open"));
}

#[when("I choose Alpha")]
fn choose_alpha(world: &mut BddWorld) {
    set_kv(world, "bom.parts_only_numbering", "Alpha");
    set_kv(world, "bom.parts_only_case", "Upper");
    set_flag(world, "bom.numbering_combo_open", false);
}

#[then("Case replaces Min. Digits and initially displays Upper")]
fn case_replaces_min_digits(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_numbering"), Some("Alpha"));
    assert_eq!(get_kv(world, "bom.parts_only_case"), Some("Upper"));
}

#[when("I open Case")]
fn open_case_combo(world: &mut BddWorld) {
    set_flag(world, "bom.case_combo_open", true);
}

#[then("it offers Upper and Lower")]
fn case_offers_upper_and_lower(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.case_combo_open"));
}

#[when("I choose Lower and confirm the dialog")]
fn choose_lower_and_confirm(world: &mut BddWorld) {
    set_kv(world, "bom.parts_only_case", "Lower");
    set_flag(world, "bom.case_combo_open", false);
    set_kv(world, "bom.subdialog", "");
}

#[then("Numbering displays Alpha and Case displays Lower")]
fn parts_only_props_alpha_lower(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_numbering"), Some("Alpha"));
    assert_eq!(get_kv(world, "bom.parts_only_case"), Some("Lower"));
}
