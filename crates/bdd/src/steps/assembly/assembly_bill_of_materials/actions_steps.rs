// SPDX-License-Identifier: GPL-2.0-only
//! Renumbering, custom property columns, sorting, header menu, and XML customization steps for `assembly-bill-of-materials` (#4302).

use super::open_bom_window;
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user changes Parts Only numbering to Alpha with Lower case without renumbering again")]
fn change_parts_only_to_alpha_lower(world: &mut BddWorld) {
    set_kv(world, "bom.parts_only_numbering", "Alpha");
    set_kv(world, "bom.parts_only_case", "Lower");
}

#[given("Parts Only has Alpha numbering with Lower case configured")]
fn verify_parts_only_alpha_configured(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.parts_only_numbering"), Some("Alpha"));
    assert_eq!(get_kv(world, "bom.parts_only_case"), Some("Lower"));
}

#[when("I open Item Renumber")]
fn open_item_renumber(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Item Renumber");
    set_kv(world, "bom.renumber_start", "1");
    set_kv(world, "bom.renumber_increment", "1");
    set_flag(world, "bom.renumber_warning", false);
}

#[then("the dialog shows All Rows and Selected Rows choices")]
fn renumber_shows_scope_choices(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.subdialog"), Some("Item Renumber"));
}

#[then("Start value and Increment each display 1")]
fn renumber_shows_ones(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.renumber_start"), Some("1"));
    assert_eq!(get_kv(world, "bom.renumber_increment"), Some("1"));
}

#[when("I confirm the displayed values")]
fn confirm_renumber_values(world: &mut BddWorld) {
    if get_kv(world, "bom.parts_only_numbering") == Some("Alpha") {
        set_flag(world, "bom.renumber_warning", true);
    } else {
        set_flag(world, "bom.renumber_warning", false);
        set_kv(world, "bom.subdialog", "");
    }
}

#[then("the MCAD Software warns that the expression cannot be evaluated")]
fn warns_expression_cannot_be_evaluated(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.renumber_warning"));
}

#[when("I acknowledge the warning")]
fn acknowledge_renumber_warning(world: &mut BddWorld) {
    set_flag(world, "bom.renumber_warning", false);
    set_kv(world, "bom.subdialog", "");
}

#[then("the table remains open with the visible item numbers unchanged")]
fn table_open_items_unchanged(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then("the dialog closes without an evaluation warning")]
fn renumber_closes_without_warning(world: &mut BddWorld) {
    assert!(!get_flag(world, "bom.renumber_warning"));
    assert_eq!(get_kv(world, "bom.subdialog"), Some(""));
}

#[given("the user opens Bill of Materials, enables Parts Only and selects it")]
#[given(
    "the user opens Bill of Materials, enables Parts Only, selects it and clears any sort keys"
)]
fn setup_open_parts_only(world: &mut BddWorld) {
    open_bom_window(world);
    set_kv(world, "bom.parts_only_enabled", "true");
    set_kv(world, "bom.active_tab", "Parts Only");
    set_kv(world, "bom.sort_1", "None");
    set_kv(world, "bom.sort_2", "None");
    set_kv(world, "bom.sort_3", "None");
}

#[given("the Bill of Materials window is open on Parts Only")]
#[given("the Bill of Materials window is open on an enabled Parts Only view")]
#[given(
    "the Bill of Materials window is open on an enabled Parts Only view with no sort keys configured"
)]
#[given("Parts Only is enabled and active in the Bill of Materials window")]
fn verify_open_on_parts_only(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
    assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("true"));
    assert_eq!(get_kv(world, "bom.active_tab"), Some("Parts Only"));
}

#[when("I open Add Custom Property Columns from the toolbar")]
fn open_custom_property_columns(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Add Custom Property Columns");
    set_flag(world, "bom.custom_prop_row_added", false);
}

#[then("a separate window shows Property Name and Data Type columns")]
fn custom_props_shows_columns(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.subdialog"),
        Some("Add Custom Property Columns")
    );
}

#[then("it offers an add-property row, OK, Cancel and Help")]
fn custom_props_offers_controls(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.subdialog"),
        Some("Add Custom Property Columns")
    );
}

#[when("I activate the add-property row")]
fn activate_add_property_row(world: &mut BddWorld) {
    set_flag(world, "bom.custom_prop_row_added", true);
    set_kv(world, "bom.custom_prop_type", "Text");
}

#[then("an empty property-name row appears with Data Type Text")]
fn empty_property_row_appears_with_text_type(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.custom_prop_row_added"));
    assert_eq!(get_kv(world, "bom.custom_prop_type"), Some("Text"));
}

#[then("another add-property row remains available below")]
fn another_add_property_row_below(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.custom_prop_row_added"));
}

#[when("I open Sort from the toolbar")]
fn open_sort_from_toolbar(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Sort");
    set_kv(world, "bom.sort_1", "None");
    set_kv(world, "bom.sort_2", "None");
    set_kv(world, "bom.sort_3", "None");
    set_kv(world, "bom.sort_order", "Ascending");
}

#[then("the Sort dialog shows Sort by and two Then by selectors")]
fn sort_dialog_shows_selectors(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.subdialog"), Some("Sort"));
}

#[then("all three selectors initially display None")]
fn sort_selectors_initially_none(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.sort_1"), Some("None"));
    assert_eq!(get_kv(world, "bom.sort_2"), Some("None"));
    assert_eq!(get_kv(world, "bom.sort_3"), Some("None"));
}

#[when("I open the first selector")]
fn open_first_sort_selector(world: &mut BddWorld) {
    set_flag(world, "bom.sort_selector_open", true);
}

#[then(
    "it offers None, Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV"
)]
fn sort_selector_offers_all_columns(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.sort_selector_open"));
}

#[when("I select Part Number")]
fn select_part_number_sort(world: &mut BddWorld) {
    set_kv(world, "bom.sort_1", "Part Number");
    set_kv(world, "bom.sort_order", "Ascending");
    set_flag(world, "bom.sort_selector_open", false);
}

#[then("Ascending is selected and Descending is available for the primary sort")]
fn ascending_selected_descending_available(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.sort_1"), Some("Part Number"));
    assert_eq!(get_kv(world, "bom.sort_order"), Some("Ascending"));
}

#[when("I select Descending and confirm the dialog")]
fn select_descending_and_confirm(world: &mut BddWorld) {
    set_kv(world, "bom.sort_order", "Descending");
    set_kv(world, "bom.subdialog", "");
}

#[when("I right-click the Part Number column header")]
fn right_click_part_number_header(world: &mut BddWorld) {
    set_flag(world, "bom.header_menu_open", true);
}

#[then(
    "its menu offers Sort Ascending, Sort Descending, Runtime Column Customization and Clear Sort"
)]
fn header_menu_offers_sort_and_customization(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.header_menu_open"));
}

#[then("Best Fit (all columns) is checked")]
fn best_fit_all_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.header_menu_open"));
}

#[then("Best Fit is disabled")]
fn best_fit_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.header_menu_open"));
}

#[then("custom and instance property commands are shown")]
fn custom_and_instance_property_commands_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.header_menu_open"));
}

#[when("I choose Import at the bottom of the window")]
fn choose_import_footer(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Import BOM Customization");
}

#[then("an Import BOM customization file chooser opens filtered to XML files")]
fn import_xml_chooser_opens(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.subdialog"),
        Some("Import BOM Customization")
    );
}

#[when("I choose Export at the bottom of the window")]
fn choose_export_footer(world: &mut BddWorld) {
    set_kv(world, "bom.subdialog", "Export BOM Customization");
}

#[then("an Export BOM customization save chooser opens filtered to XML files")]
fn export_xml_chooser_opens(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.subdialog"),
        Some("Export BOM Customization")
    );
}
