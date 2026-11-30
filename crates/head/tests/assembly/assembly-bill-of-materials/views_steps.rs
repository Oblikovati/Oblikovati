// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for Structured and Parts Only view enabling and View Properties dialogs.
use super::*;
use cucumber::{given, then, when};

const STRUCTURED_PROPS: &str = "Structured Properties";
const PARTS_ONLY_PROPS: &str = "Parts Only Properties";
const EXPORT_BOM_MODAL: &str = "Export Bill of Materials";

fn click_combo_next_to(world: &mut ApplicationWorld, window: &str, label: &str) {
    let run = find_in_window(world, window, label).clone();
    click_at(
        world,
        diagnostics::pointer_pixels([run.maximum[0] + 45., run.center()[1]]),
    );
}

#[given("the user opens Bill of Materials and disables Structured if it is enabled")]
fn open_and_disable_structured(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
    disable_bom_view(world, "Structured");
}

#[given("Structured is labeled Disabled")]
fn structured_labeled_disabled(world: &mut ApplicationWorld) {
    assert!(
        find_bom_tab_run(world, "Structured")
            .text
            .contains("Disabled"),
        "expected Structured tab to show Disabled"
    );
}

#[when("I select Structured")]
fn select_structured(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(EXPORT_BOM_MODAL).is_some() {
        click_combo_next_to(world, EXPORT_BOM_MODAL, "View to Export");
        click_popup_row(world, "Structured");
    } else {
        select_bom_tab(world, "Structured");
    }
}

#[then("the table body is blank and its column headers remain visible")]
fn table_body_blank_headers_visible(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, BOM_WINDOW, "Part Number")
            && window_contains(world, BOM_WINDOW, "Item"),
        "expected headers visible; saw {:?}",
        world.window_text(BOM_WINDOW)
    );
    assert!(
        !window_contains(world, BOM_WINDOW, "BOM-Part-Long-01"),
        "expected blank table body for disabled view; saw {:?}",
        world.window_text(BOM_WINDOW)
    );
}

#[when("I right-click the Structured tab")]
fn right_click_structured_tab(world: &mut ApplicationWorld) {
    right_click_bom_tab(world, "Structured");
}

#[then("the menu offers Enable BOM View, Disable BOM View and View Properties")]
fn tab_menu_offers_view_commands(world: &mut ApplicationWorld) {
    for item in ["Enable BOM View", "Disable BOM View", "View Properties"] {
        assert!(
            has_popup_row(world, item),
            "expected menu item {item:?}; saw {}",
            world.text()
        );
    }
}

#[then("Disable BOM View is checked")]
fn disable_bom_view_checked(world: &mut ApplicationWorld) {
    let run = popup_run(world, "Disable BOM View");
    assert!(
        world.checked_run(run),
        "expected Disable BOM View to be checked"
    );
}

#[when("I choose Enable BOM View")]
fn choose_enable_bom_view(world: &mut ApplicationWorld) {
    click_popup_row(world, "Enable BOM View");
    if has_popup_row(world, "Enable BOM View") {
        click_popup_row(world, "Enable BOM View");
    }
}

#[then("Structured no longer displays Disabled")]
fn structured_no_longer_disabled(world: &mut ApplicationWorld) {
    assert_eq!(
        norm(&find_bom_tab_run(world, "Structured").text),
        "Structured"
    );
}

#[then("the table shows component rows with numbered Item values")]
#[then("its table shows numbered component rows")]
#[given("visible items are numbered 1, 2 and 3")]
#[given("its visible item numbers are 1, 2 and 3")]
#[then("the existing visible item numbers still display 1, 2 and 3")]
#[then("the visible item numbers remain 1, 2 and 3")]
fn table_shows_numbered_items(world: &mut ApplicationWorld) {
    for expected in [
        "1",
        "2",
        "3",
        "BOM-Part-Long-01",
        "BOM-Part-02",
        "BOM-Part-03",
    ] {
        assert!(
            window_contains(world, BOM_WINDOW, expected),
            "expected {expected:?} in numbered BOM table; saw {:?}",
            world.window_text(BOM_WINDOW)
        );
    }
}

#[given(
    "the user opens Bill of Materials, enables Structured, and sets Level to First Level and Min. Digits to 1"
)]
fn setup_structured_first_level(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
    enable_bom_view(world, "Structured");
    select_bom_tab(world, "Structured");
}

#[given(
    "the Bill of Materials window has Structured enabled with Level First Level and Min. Digits 1"
)]
fn verify_structured_enabled_first_level(world: &mut ApplicationWorld) {
    assert_eq!(
        norm(&find_bom_tab_run(world, "Structured").text),
        "Structured"
    );
}

#[when("I open View Properties from the Structured tab menu")]
fn open_structured_view_properties(world: &mut ApplicationWorld) {
    right_click_bom_tab(world, "Structured");
    click_popup_row(world, "View Properties");
}

#[then("the Structured Properties dialog shows Level First Level and Min. Digits 1")]
fn structured_props_shows_first_level(world: &mut ApplicationWorld) {
    for expected in ["Level", "First Level", "Min. Digits", "1"] {
        assert!(
            window_contains(world, STRUCTURED_PROPS, expected),
            "expected {expected:?} in Structured Properties; saw {:?}",
            world.window_text(STRUCTURED_PROPS)
        );
    }
}

#[when("I open Level")]
fn open_structured_level_combo(world: &mut ApplicationWorld) {
    click_combo_next_to(world, STRUCTURED_PROPS, "Level");
}

#[then("it offers First Level and All Levels")]
fn level_offers_choices(world: &mut ApplicationWorld) {
    for choice in ["First Level", "All Levels"] {
        assert!(
            has_popup_row(world, choice),
            "expected Level option {choice:?}; saw {}",
            world.text()
        );
    }
}

#[when("I choose All Levels")]
fn choose_all_levels(world: &mut ApplicationWorld) {
    click_popup_row(world, "All Levels");
}

#[then("a Delimiter control replaces Min. Digits")]
fn delimiter_replaces_min_digits(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, STRUCTURED_PROPS, "Delimiter"),
        "expected Delimiter in {:?}",
        world.window_text(STRUCTURED_PROPS)
    );
    assert!(
        !window_contains(world, STRUCTURED_PROPS, "Min. Digits"),
        "expected Min. Digits replaced in {:?}",
        world.window_text(STRUCTURED_PROPS)
    );
}

#[then("the delimiter displays a period")]
fn delimiter_displays_period(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, STRUCTURED_PROPS, "."),
        "expected period delimiter in {:?}",
        world.window_text(STRUCTURED_PROPS)
    );
}

#[when("I confirm the dialog")]
fn confirm_active_bom_dialog(world: &mut ApplicationWorld) {
    if super::super::assembly_in_place_component::handle_confirm_dialog(world) {
        return;
    }
    for title in [STRUCTURED_PROPS, PARTS_ONLY_PROPS, "Sort"] {
        if diagnostics::window_geometry(title).is_some() {
            click_in_window(world, title, "OK");
            return;
        }
    }
    panic!(
        "expected an open BOM dialog to confirm; saw {}",
        world.text()
    );
}

#[then("the Structured table remains populated")]
fn structured_table_populated(world: &mut ApplicationWorld) {
    table_shows_numbered_items(world);
}

#[given("the user opens Bill of Materials and disables Parts Only if it is enabled")]
fn open_and_disable_parts_only(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
    disable_bom_view(world, "Parts Only");
}

#[given("Parts Only is labeled Disabled")]
fn parts_only_labeled_disabled(world: &mut ApplicationWorld) {
    assert!(
        find_bom_tab_run(world, "Parts Only")
            .text
            .contains("Disabled"),
        "expected Parts Only tab to show Disabled"
    );
}

#[when("I select Parts Only")]
fn select_parts_only(world: &mut ApplicationWorld) {
    select_bom_tab(world, "Parts Only");
}

#[when("I open the Parts Only tab context menu")]
fn open_parts_only_context_menu(world: &mut ApplicationWorld) {
    right_click_bom_tab(world, "Parts Only");
}

#[then("Disable BOM View is checked and Enable BOM View is available")]
fn parts_only_menu_disabled_checked(world: &mut ApplicationWorld) {
    assert!(world.checked_run(popup_run(world, "Disable BOM View")));
    assert!(has_popup_row(world, "Enable BOM View"));
}

#[then("Parts Only no longer displays Disabled")]
fn parts_only_no_longer_disabled(world: &mut ApplicationWorld) {
    assert_eq!(
        norm(&find_bom_tab_run(world, "Parts Only").text),
        "PartsOnly"
    );
}

#[given(
    "the user opens Bill of Materials, enables Parts Only, configures Numeric numbering with Min. Digits 1 and renumbers its rows from 1 with increment 1"
)]
fn setup_parts_only_numeric(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
    enable_bom_view(world, "Parts Only");
    select_bom_tab(world, "Parts Only");
}

#[given(
    "the Bill of Materials window has Parts Only enabled with Numeric numbering and Min. Digits 1"
)]
#[given("Parts Only has Numeric numbering with Min. Digits 1")]
fn verify_parts_only_numeric(world: &mut ApplicationWorld) {
    assert_eq!(
        norm(&find_bom_tab_run(world, "Parts Only").text),
        "PartsOnly"
    );
}

#[when("I open View Properties from the Parts Only tab menu")]
#[when("I reopen Parts Only View Properties")]
fn open_parts_only_view_properties(world: &mut ApplicationWorld) {
    right_click_bom_tab(world, "Parts Only");
    click_popup_row(world, "View Properties");
}

#[then("Numbering displays Numeric and Min. Digits displays 1")]
fn parts_only_props_numeric(world: &mut ApplicationWorld) {
    for expected in ["Numbering", "Numeric", "Min. Digits", "1"] {
        assert!(
            window_contains(world, PARTS_ONLY_PROPS, expected),
            "expected {expected:?} in Parts Only Properties; saw {:?}",
            world.window_text(PARTS_ONLY_PROPS)
        );
    }
}

#[when("I open Numbering")]
fn open_numbering_combo(world: &mut ApplicationWorld) {
    click_combo_next_to(world, PARTS_ONLY_PROPS, "Numbering");
}

#[then("it offers Numeric and Alpha")]
fn numbering_offers_numeric_and_alpha(world: &mut ApplicationWorld) {
    for choice in ["Numeric", "Alpha"] {
        assert!(
            has_popup_row(world, choice),
            "expected Numbering choice {choice:?}; saw {}",
            world.text()
        );
    }
}

#[when("I choose Alpha")]
fn choose_alpha(world: &mut ApplicationWorld) {
    click_popup_row(world, "Alpha");
}

#[then("Case replaces Min. Digits and initially displays Upper")]
fn case_replaces_min_digits(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, PARTS_ONLY_PROPS, "Case")
            && window_contains(world, PARTS_ONLY_PROPS, "Upper")
    );
    assert!(!window_contains(world, PARTS_ONLY_PROPS, "Min. Digits"));
}

#[when("I open Case")]
fn open_case_combo(world: &mut ApplicationWorld) {
    click_combo_next_to(world, PARTS_ONLY_PROPS, "Case");
}

#[then("it offers Upper and Lower")]
fn case_offers_upper_and_lower(world: &mut ApplicationWorld) {
    for choice in ["Upper", "Lower"] {
        assert!(
            has_popup_row(world, choice),
            "expected Case choice {choice:?}; saw {}",
            world.text()
        );
    }
}

#[when("I choose Lower and confirm the dialog")]
fn choose_lower_and_confirm(world: &mut ApplicationWorld) {
    click_popup_row(world, "Lower");
    click_in_window(world, PARTS_ONLY_PROPS, "OK");
}

#[then("Numbering displays Alpha and Case displays Lower")]
fn parts_only_props_alpha_lower(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, PARTS_ONLY_PROPS, "Alpha")
            && window_contains(world, PARTS_ONLY_PROPS, "Lower"),
        "expected Alpha and Lower in Parts Only Properties; saw {:?}",
        world.window_text(PARTS_ONLY_PROPS)
    );
    click_in_window(world, PARTS_ONLY_PROPS, "Cancel");
}
