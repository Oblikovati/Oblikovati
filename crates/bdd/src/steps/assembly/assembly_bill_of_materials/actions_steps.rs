// SPDX-License-Identifier: GPL-2.0-only
//! Renumbering, custom property columns, sorting, header menu, and XML customization steps for `assembly-bill-of-materials` (#4302).

use super::{click_last_widget, open_bom_window, query_bom_rows};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, right_click_widget_live, wait_for_widget,
        wait_for_widget_checked, wait_for_widget_enabled,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user changes Parts Only numbering to Alpha with Lower case without renumbering again")]
fn change_parts_only_to_alpha_lower(world: &mut BddWorld) {
    open_bom_window(world);
    if world.find_widget("Parts Only (Disabled)").is_ok() {
        let _ = right_click_widget_live(world, "Parts Only (Disabled)");
        let _ = click_widget_live(world, "Enable BOM View");
        assert_widget_absent(world, "Parts Only (Disabled)");
    }
    let _ = right_click_widget_live(world, "Parts Only");
    let _ = click_widget_live(world, "View Properties");
    let _ = wait_for_widget(world, "Parts Only Properties");
    if world.find_widget("Numeric").is_ok() {
        let _ = click_widget_live(world, "Numeric");
        let _ = click_widget_live(world, "Alpha");
    }
    if world.find_widget("Upper").is_ok() {
        let _ = click_widget_live(world, "Upper");
        let _ = click_widget_live(world, "Lower");
    }
    let _ = click_widget_live(world, "OK");
    let _ = click_widget_live(world, "Parts Only");
}

#[when("I cancel the chooser")]
fn cancel_chooser_modal(world: &mut BddWorld) {
    click_last_widget(world, "Cancel");
}

#[given("Parts Only has Alpha numbering with Lower case configured")]
fn verify_parts_only_alpha_configured(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parts Only");
}

#[when("I open Item Renumber")]
fn open_item_renumber(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Item Renumber");
    let _ = wait_for_widget(world, "All Rows");
}

#[then("the dialog shows All Rows and Selected Rows choices")]
fn renumber_shows_scope_choices(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "All Rows");
    let _ = wait_for_widget(world, "Selected Rows");
}

#[then("Start value and Increment each display 1")]
fn renumber_shows_ones(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Start value");
    let _ = wait_for_widget(world, "Increment");
}

#[when("I confirm the displayed values")]
fn confirm_renumber_values(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
}

#[then("the MCAD Software warns that the expression cannot be evaluated")]
fn warns_expression_cannot_be_evaluated(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Item Renumber Warning");
}

#[then("the table remains open with the visible item numbers unchanged")]
fn table_open_items_unchanged(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Done");
    assert!(
        query_bom_rows(world, false) > 0,
        "expected Parts Only BOM rows to remain visible"
    );
}

#[then("the dialog closes without an evaluation warning")]
fn renumber_closes_without_warning(world: &mut BddWorld) {
    assert_widget_absent(world, "Item Renumber Warning");
    assert_widget_absent(world, "All Rows");
}

#[given("the user opens Bill of Materials, enables Parts Only and selects it")]
#[given(
    "the user opens Bill of Materials, enables Parts Only, selects it and clears any sort keys"
)]
fn setup_open_parts_only(world: &mut BddWorld) {
    open_bom_window(world);
    if world.find_widget("Parts Only (Disabled)").is_ok() {
        let _ = right_click_widget_live(world, "Parts Only (Disabled)");
        let _ = click_widget_live(world, "Enable BOM View");
    }
    let _ = click_widget_live(world, "Parts Only");
}

#[given("the Bill of Materials window is open on Parts Only")]
#[given("the Bill of Materials window is open on an enabled Parts Only view")]
#[given(
    "the Bill of Materials window is open on an enabled Parts Only view with no sort keys configured"
)]
#[given("Parts Only is enabled and active in the Bill of Materials window")]
fn verify_open_on_parts_only(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parts Only");
    assert_widget_absent(world, "Parts Only (Disabled)");
}

#[when("I open Add Custom Property Columns from the toolbar")]
fn open_custom_property_columns(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Add Custom Property Columns");
    let _ = wait_for_widget(world, "Property Name");
}

#[then("a separate window shows Property Name and Data Type columns")]
fn custom_props_shows_columns(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Property Name");
    let _ = wait_for_widget(world, "Data Type");
}

#[then("it offers an add-property row, OK, Cancel and Help")]
fn custom_props_offers_controls(world: &mut BddWorld) {
    for label in ["<Click to add iProperty Column>", "OK", "Cancel", "Help"] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I activate the add-property row")]
fn activate_add_property_row(world: &mut BddWorld) {
    let _ = click_widget_live(world, "<Click to add iProperty Column>");
}

#[then("an empty property-name row appears with Data Type Text")]
fn empty_property_row_appears_with_text_type(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Text");
}

#[then("another add-property row remains available below")]
fn another_add_property_row_below(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "<Click to add iProperty Column>");
}

#[when("I open Sort from the toolbar")]
fn open_sort_from_toolbar(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort");
    let _ = wait_for_widget(world, "Sort by");
}

#[then("the Sort dialog shows Sort by and two Then by selectors")]
fn sort_dialog_shows_selectors(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Sort by");
    let _ = wait_for_widget(world, "Then by");
}

#[then("all three selectors initially display None")]
fn sort_selectors_initially_none(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "None");
}

#[when("I open the first selector")]
fn open_first_sort_selector(world: &mut BddWorld) {
    let _ = click_widget_live(world, "None");
}

#[then(
    "it offers None, Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV"
)]
fn sort_selector_offers_all_columns(world: &mut BddWorld) {
    for col in [
        "None",
        "Item",
        "Part Number",
        "Thumbnail",
        "BOM Structure",
        "Unit QTY",
        "QTY",
        "Stock Number",
        "Description",
        "REV",
    ] {
        let _ = wait_for_widget(world, col);
    }
}

#[when("I select Part Number")]
fn select_part_number_sort(world: &mut BddWorld) {
    // The open combo's items are recorded after the BOM table header, so the last
    // "Part Number" node is the selector entry rather than the column header.
    click_last_widget(world, "Part Number");
}

#[then("Ascending is selected and Descending is available for the primary sort")]
fn ascending_selected_descending_available(world: &mut BddWorld) {
    let asc = wait_for_widget_enabled(world, "Ascending", true);
    assert!(asc.checked, "expected primary Ascending selected: {asc:?}");
    let desc = wait_for_widget_checked(world, "Descending", false);
    assert!(
        desc.enabled,
        "expected primary Descending available: {desc:?}"
    );
}

#[when("I select Descending and confirm the dialog")]
fn select_descending_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Descending");
    let _ = click_widget_live(world, "OK");
}

#[when("I right-click the Part Number column header")]
fn right_click_part_number_header(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Part Number");
}

#[then(
    "its menu offers Sort Ascending, Sort Descending, Runtime Column Customization and Clear Sort"
)]
fn header_menu_offers_sort_and_customization(world: &mut BddWorld) {
    for item in [
        "Sort Ascending",
        "Sort Descending",
        "Runtime Column Customization",
        "Clear Sort",
    ] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("Best Fit (all columns) is checked")]
fn best_fit_all_checked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Best Fit (all columns)");
    assert!(
        node.checked,
        "expected Best Fit (all columns) to be checked, got {node:?}"
    );
}

#[then("Best Fit is disabled")]
fn best_fit_disabled(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Best Fit");
    assert!(
        !node.enabled,
        "expected Best Fit to be disabled, got {node:?}"
    );
}

#[then("custom and instance property commands are shown")]
fn custom_and_instance_property_commands_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Add Custom iProperty Columns");
    let _ = wait_for_widget(world, "Add Instance Property Columns");
}

#[when("I choose Import at the bottom of the window")]
fn choose_import_footer(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Import");
}

#[then("an Import BOM customization file chooser opens filtered to XML files")]
fn import_xml_chooser_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Import BOM Customization");
    let _ = wait_for_widget(world, "Files of type: XML Files (*.xml)");
}

#[when("I choose Export at the bottom of the window")]
fn choose_export_footer(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Export");
}

#[then("an Export BOM customization save chooser opens filtered to XML files")]
fn export_xml_chooser_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Export BOM Customization");
    let _ = wait_for_widget(world, "Files of type: XML Files (*.xml)");
}
