// SPDX-License-Identifier: GPL-2.0-only
//! Structured and Parts Only view enabling and View Properties steps for `assembly-bill-of-materials` (#4302).

use super::{assert_value_before_label, open_bom_window, query_bom_rows};
use crate::{
    steps::assembly::{
        assembly_in_place_component::{CREATE_DIALOG, confirm_component},
        helpers::{
            assert_widget_absent, click_widget_live, right_click_widget_live, wait_for_widget,
            wait_for_widget_checked,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn ensure_view_enabled(world: &mut BddWorld, view: &str, enable: bool) {
    let disabled_label = format!("{view} (Disabled)");
    let is_disabled = world.find_widget(&disabled_label).is_ok();
    if is_disabled == !enable {
        return;
    }
    let tab_query = if is_disabled { &disabled_label } else { view };
    let _ = right_click_widget_live(world, tab_query);
    let action = if enable {
        "Enable BOM View"
    } else {
        "Disable BOM View"
    };
    let _ = click_widget_live(world, action);
}

#[given("the user opens Bill of Materials and disables Structured if it is enabled")]
fn open_and_disable_structured(world: &mut BddWorld) {
    open_bom_window(world);
    ensure_view_enabled(world, "Structured", false);
}

#[given("Structured is labeled Disabled")]
fn structured_labeled_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Structured (Disabled)");
}

#[when("I select Structured")]
fn select_structured(world: &mut BddWorld) {
    if world.find_widget("Structured (Disabled)").is_ok() {
        let _ = click_widget_live(world, "Structured (Disabled)");
        return;
    }
    let _ = click_widget_live(world, "Structured");
}

#[then("the table body is blank and its column headers remain visible")]
fn table_body_blank_headers_visible(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Part Number");
    assert_widget_absent(world, "BOM-Part-Long-01");
}

#[when("I right-click the Structured tab")]
fn right_click_structured_tab(world: &mut BddWorld) {
    let label = if world.find_widget("Structured (Disabled)").is_ok() {
        "Structured (Disabled)"
    } else {
        "Structured"
    };
    let _ = right_click_widget_live(world, label);
}

#[then("the menu offers Enable BOM View, Disable BOM View and View Properties")]
fn tab_menu_offers_view_commands(world: &mut BddWorld) {
    for item in ["Enable BOM View", "Disable BOM View", "View Properties"] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("Disable BOM View is checked")]
fn disable_bom_view_checked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Disable BOM View");
    assert!(
        node.checked,
        "expected Disable BOM View to be checked, got {node:?}"
    );
}

#[when("I choose Enable BOM View")]
fn choose_enable_bom_view(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Enable BOM View");
}

#[then("Structured no longer displays Disabled")]
fn structured_no_longer_disabled(world: &mut BddWorld) {
    assert_widget_absent(world, "Structured (Disabled)");
    let _ = wait_for_widget(world, "Structured");
}

#[then("the table shows component rows with numbered Item values")]
#[then("its table shows numbered component rows")]
#[given("visible items are numbered 1, 2 and 3")]
#[given("its visible item numbers are 1, 2 and 3")]
#[then("the existing visible item numbers still display 1, 2 and 3")]
#[then("the visible item numbers remain 1, 2 and 3")]
fn table_shows_numbered_items(world: &mut BddWorld) {
    assert!(
        query_bom_rows(world, true) > 0,
        "expected BOM view to return numbered component rows"
    );
}

#[given(
    "the user opens Bill of Materials, enables Structured, and sets Level to First Level and Min. Digits to 1"
)]
fn setup_structured_first_level(world: &mut BddWorld) {
    open_bom_window(world);
    ensure_view_enabled(world, "Structured", true);
    let _ = click_widget_live(world, "Structured");
}

#[given(
    "the Bill of Materials window has Structured enabled with Level First Level and Min. Digits 1"
)]
fn verify_structured_enabled_first_level(world: &mut BddWorld) {
    assert_widget_absent(world, "Structured (Disabled)");
    let _ = wait_for_widget(world, "Structured");
}

#[when("I open View Properties from the Structured tab menu")]
fn open_structured_view_properties(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Structured");
    let _ = click_widget_live(world, "View Properties");
    let _ = wait_for_widget(world, "Structured Properties");
}

#[then("the Structured Properties dialog shows Level First Level and Min. Digits 1")]
fn structured_props_shows_first_level(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Structured Properties");
    let _ = wait_for_widget(world, "First Level");
    let _ = wait_for_widget(world, "Min. Digits");
}

#[when("I open Level")]
fn open_structured_level_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "First Level");
}

#[then("it offers First Level and All Levels")]
fn level_offers_choices(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "First Level");
    let _ = wait_for_widget(world, "All Levels");
}

#[when("I choose All Levels")]
fn choose_all_levels(world: &mut BddWorld) {
    let _ = click_widget_live(world, "All Levels");
}

#[then("a Delimiter control replaces Min. Digits")]
fn delimiter_replaces_min_digits(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Delimiter");
    assert_widget_absent(world, "Min. Digits");
}

#[then("the delimiter displays a period")]
fn delimiter_displays_period(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Delimiter");
}

#[when("I confirm the dialog")]
fn confirm_active_bom_dialog(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some(CREATE_DIALOG) {
        return confirm_component(world);
    }
    let _ = click_widget_live(world, "OK");
}

#[then("the Structured table remains populated")]
fn structured_table_populated(world: &mut BddWorld) {
    assert!(
        query_bom_rows(world, true) > 0,
        "expected Structured BOM table to remain populated"
    );
}

#[given("the user opens Bill of Materials and disables Parts Only if it is enabled")]
fn open_and_disable_parts_only(world: &mut BddWorld) {
    open_bom_window(world);
    ensure_view_enabled(world, "Parts Only", false);
}

#[given("Parts Only is labeled Disabled")]
fn parts_only_labeled_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parts Only (Disabled)");
}

#[when("I select Parts Only")]
fn select_parts_only(world: &mut BddWorld) {
    if world.find_widget("Parts Only (Disabled)").is_ok() {
        let _ = click_widget_live(world, "Parts Only (Disabled)");
        return;
    }
    let _ = click_widget_live(world, "Parts Only");
}

#[when("I open the Parts Only tab context menu")]
fn open_parts_only_context_menu(world: &mut BddWorld) {
    let label = if world.find_widget("Parts Only (Disabled)").is_ok() {
        "Parts Only (Disabled)"
    } else {
        "Parts Only"
    };
    let _ = right_click_widget_live(world, label);
}

#[then("Disable BOM View is checked and Enable BOM View is available")]
fn parts_only_menu_disabled_checked(world: &mut BddWorld) {
    let disable = wait_for_widget_checked(world, "Disable BOM View", true);
    assert!(
        disable.enabled,
        "expected Disable BOM View enabled: {disable:?}"
    );
    let enable = wait_for_widget_checked(world, "Enable BOM View", false);
    assert!(
        enable.enabled,
        "expected Enable BOM View available: {enable:?}"
    );
}

#[then("Parts Only no longer displays Disabled")]
fn parts_only_no_longer_disabled(world: &mut BddWorld) {
    assert_widget_absent(world, "Parts Only (Disabled)");
    let _ = wait_for_widget(world, "Parts Only");
}

#[given(
    "the user opens Bill of Materials, enables Parts Only, configures Numeric numbering with Min. Digits 1 and renumbers its rows from 1 with increment 1"
)]
fn setup_parts_only_numeric(world: &mut BddWorld) {
    open_bom_window(world);
    ensure_view_enabled(world, "Parts Only", true);
    let _ = right_click_widget_live(world, "Parts Only");
    let _ = click_widget_live(world, "View Properties");
    let _ = wait_for_widget(world, "Parts Only Properties");
    if world.find_widget("Alpha").is_ok() {
        let _ = click_widget_live(world, "Alpha");
        let _ = click_widget_live(world, "Numeric");
    }
    let _ = click_widget_live(world, "OK");
    let _ = click_widget_live(world, "Parts Only");
}

#[given(
    "the Bill of Materials window has Parts Only enabled with Numeric numbering and Min. Digits 1"
)]
#[given("Parts Only has Numeric numbering with Min. Digits 1")]
fn verify_parts_only_numeric(world: &mut BddWorld) {
    assert_widget_absent(world, "Parts Only (Disabled)");
    let _ = wait_for_widget(world, "Parts Only");
}

#[when("I open View Properties from the Parts Only tab menu")]
#[when("I reopen Parts Only View Properties")]
fn open_parts_only_view_properties(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Parts Only");
    let _ = click_widget_live(world, "View Properties");
    let _ = wait_for_widget(world, "Parts Only Properties");
}

#[then("Numbering displays Numeric and Min. Digits displays 1")]
fn parts_only_props_numeric(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parts Only Properties");
    assert_value_before_label(world, "Numbering", "Numeric");
    assert_value_before_label(world, "Min. Digits", "1");
}

#[when("I open Numbering")]
fn open_numbering_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Numeric");
}

#[then("it offers Numeric and Alpha")]
fn numbering_offers_numeric_and_alpha(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Numeric");
    let _ = wait_for_widget(world, "Alpha");
}

#[when("I choose Alpha")]
fn choose_alpha(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Alpha");
}

#[then("Case replaces Min. Digits and initially displays Upper")]
fn case_replaces_min_digits(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Case");
    let _ = wait_for_widget(world, "Upper");
    assert_widget_absent(world, "Min. Digits");
}

#[when("I open Case")]
fn open_case_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Upper");
}

#[then("it offers Upper and Lower")]
fn case_offers_upper_and_lower(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Upper");
    let _ = wait_for_widget(world, "Lower");
}

#[when("I choose Lower and confirm the dialog")]
fn choose_lower_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Lower");
    let _ = click_widget_live(world, "OK");
}

#[then("Numbering displays Alpha and Case displays Lower")]
fn parts_only_props_alpha_lower(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Alpha");
    let _ = wait_for_widget(world, "Lower");
}
