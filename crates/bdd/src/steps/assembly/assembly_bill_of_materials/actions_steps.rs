// SPDX-License-Identifier: GPL-2.0-only
//! Renumbering, custom property columns, sorting, header menu, and XML customization steps for `assembly-bill-of-materials` (#4302).

use super::{
    choose, enable_view, grid, leave_dialog, open_bom_window, open_view_properties, select_tab,
};
use crate::{
    a11y::A11yNode,
    steps::{
        assembly::helpers::{click_widget_live, right_click_widget_live, wait_for_widget},
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ADD_ROW: &str = "<Click to add iProperty Column>";
const WARNING: &str = "Item Renumber Warning";

/// Each control `name` of the dialog in front, from top to bottom; the captions do not count.
fn controls(world: &BddWorld, name: &str) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query the dialog");
    let own = |node: &A11yNode| node.name == name && node.role != "label" && node.bounds.is_some();
    nodes.into_iter().filter(own).collect()
}

#[given("the user changes Parts Only numbering to Alpha with Lower case without renumbering again")]
fn change_parts_only_to_alpha_lower(world: &mut BddWorld) {
    open_view_properties(world, "Parts Only");
    choose(world, "Numbering", "Alpha");
    choose(world, "Case", "Lower");
    leave_dialog(world, "Parts Only Properties", "OK");
}

#[when("I cancel the chooser")]
fn cancel_chooser_modal(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    expect::text_absent(world, &["Files of type"]);
}

#[given("Parts Only has Alpha numbering with Lower case configured")]
fn verify_parts_only_alpha_configured(world: &mut BddWorld) {
    open_view_properties(world, "Parts Only");
    expect::field_value(world, "Numbering", "Alpha");
    expect::field_value(world, "Case", "Lower");
    leave_dialog(world, "Parts Only Properties", "Cancel");
}

pub(super) fn renumber_from_one(world: &mut BddWorld) {
    open_item_renumber(world);
    renumber_shows_ones(world);
    expect::radio_chosen(world, "All Rows");
    confirm_renumber_values(world);
    renumber_closes_without_warning(world);
}

#[when("I open Item Renumber")]
fn open_item_renumber(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Item Renumber");
    let _ = wait_for_widget(world, "All Rows");
}

#[then("the dialog shows All Rows and Selected Rows choices")]
fn renumber_shows_scope_choices(world: &mut BddWorld) {
    expect::radio_chosen(world, "All Rows");
    expect::widget_checked(world, &["Selected Rows"], false);
}

#[then("Start value and Increment each display 1")]
fn renumber_shows_ones(world: &mut BddWorld) {
    expect::field_value(world, "Start value", "1");
    expect::field_value(world, "Increment", "1");
}

#[when("I confirm the displayed values")]
fn confirm_renumber_values(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
}

#[then("the MCAD Software warns that the expression cannot be evaluated")]
fn warns_expression_cannot_be_evaluated(world: &mut BddWorld) {
    let warning = wait_for_widget(world, WARNING);
    assert!(warning.modal, "the warning must wait for an answer");
    expect::text_shown(world, &["cannot be evaluated"]);
}

#[then("the dialog closes without an evaluation warning")]
fn renumber_closes_without_warning(world: &mut BddWorld) {
    expect::text_absent(world, &["All Rows", "cannot be evaluated"]);
    expect::dialog_absent(world, WARNING);
}

#[given("the user opens Bill of Materials, enables Parts Only and selects it")]
fn setup_open_parts_only(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view(world, "Parts Only", true);
    select_tab(world, "Parts Only");
}

#[given(
    "the user opens Bill of Materials, enables Parts Only, selects it and clears any sort keys"
)]
fn setup_parts_only_without_sort(world: &mut BddWorld) {
    setup_open_parts_only(world);
    open_sort_from_toolbar(world);
    if controls(world, "Sort by")[0].value != "None" {
        choose(world, "Sort by", "None");
    }
    leave_dialog(world, "Sort", "OK");
}

#[given("the Bill of Materials window is open on Parts Only")]
#[given("the Bill of Materials window is open on an enabled Parts Only view")]
#[given("Parts Only is enabled and active in the Bill of Materials window")]
#[given("Parts Only is active")]
fn verify_open_on_parts_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["Parts Only"], true);
}

#[given(
    "the Bill of Materials window is open on an enabled Parts Only view with no sort keys configured"
)]
fn verify_parts_only_without_sort(world: &mut BddWorld) {
    verify_open_on_parts_only(world);
    open_sort_from_toolbar(world);
    sort_selectors_initially_none(world);
    leave_dialog(world, "Sort", "Cancel");
}

#[when("I open Add Custom Property Columns from the toolbar")]
fn open_custom_property_columns(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Add Custom Property Columns");
    let _ = wait_for_widget(world, ADD_ROW);
}

#[then("a separate window shows Property Name and Data Type columns")]
fn custom_props_shows_columns(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query the windows");
    let is_window = |node: &A11yNode| node.modal && node.name == "Add Custom Property Columns";
    assert!(nodes.iter().any(is_window), "expected a separate window");
    expect::text_shown(world, &["Property Name", "Data Type"]);
}

#[then("it offers an add-property row, OK, Cancel and Help")]
fn custom_props_offers_controls(world: &mut BddWorld) {
    expect::widget_enabled(world, &[ADD_ROW, "OK", "Cancel", "Help"], true);
}

#[when("I activate the add-property row")]
fn activate_add_property_row(world: &mut BddWorld) {
    let _ = click_widget_live(world, ADD_ROW);
}

#[then("an empty property-name row appears with Data Type Text")]
fn empty_property_row_appears_with_text_type(world: &mut BddWorld) {
    expect::field_value(world, "Property Name", "");
    expect::field_value(world, "Data Type", "Text");
}

#[then("another add-property row remains available below")]
fn another_add_property_row_below(world: &mut BddWorld) {
    let row = controls(world, ADD_ROW)[0].bounds.expect("an area")[1];
    let name = controls(world, "Property Name")[0].bounds.expect("an area")[1];
    assert!(
        row > name,
        "add row at {row}, expected below the new row {name}"
    );
    leave_dialog(world, "Add Custom Property Columns", "Cancel");
}

#[when("I open Sort from the toolbar")]
fn open_sort_from_toolbar(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort");
    let _ = wait_for_widget(world, "Sort by");
}

#[then("the Sort dialog shows Sort by and two Then by selectors")]
fn sort_dialog_shows_selectors(world: &mut BddWorld) {
    let counts = ["Sort by", "Then by"].map(|name| controls(world, name).len());
    assert_eq!(counts, [1, 2], "the lists Sort by and Then by");
}

#[then("all three selectors initially display None")]
fn sort_selectors_initially_none(world: &mut BddWorld) {
    let lists = ["Sort by", "Then by"].map(|name| controls(world, name));
    for list in lists.iter().flatten() {
        assert_eq!(list.value, "None", "the list {:?}", list.name);
    }
}

#[when("I open the first selector")]
fn open_first_sort_selector(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort by");
    let _ = wait_for_widget(world, "None");
}

#[then(
    "it offers None, Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV"
)]
fn sort_selector_offers_all_columns(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query the list");
    let names: Vec<_> = nodes.iter().map(|node| node.name.as_str()).collect();
    let first = names.iter().rposition(|name| *name == "None");
    let offered = &names[first.expect("the list has None")..];
    let expected = [&["None"], &super::export_steps::EXPORT_COLUMNS[..]].concat();
    assert!(
        offered.starts_with(&expected),
        "expected {expected:?}, got {offered:?}"
    );
}

#[when("I select Part Number")]
fn select_part_number_sort(world: &mut BddWorld) {
    super::click_row(world, "Part Number");
    expect::field_value(world, "Sort by", "Part Number");
}

/// The buttons of the first list are above those of the other lists.
#[then("Ascending is selected and Descending is available for the primary sort")]
fn ascending_selected_descending_available(world: &mut BddWorld) {
    let ascending = &controls(world, "Ascending")[0];
    let descending = &controls(world, "Descending")[0];
    assert!(ascending.checked && ascending.enabled, "{ascending:?}");
    assert!(!descending.checked && descending.enabled, "{descending:?}");
}

#[when("I select Descending and confirm the dialog")]
fn select_descending_and_confirm(world: &mut BddWorld) {
    let button = controls(world, "Descending")[0].center();
    let clicked = world.click_at(button.expect("Descending has an area"));
    clicked.expect("click Descending");
    leave_dialog(world, "Sort", "OK");
    let [first, second, third] = super::PART_NUMBERS;
    // "L" is after "0", thus the long name is the first one in this order.
    grid::assert_column(world, "Part Number", &[first, third, second]);
}

#[when("I right-click the Part Number column header")]
fn right_click_part_number_header(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Part Number");
}

#[then(
    "its menu offers Sort Ascending, Sort Descending, Runtime Column Customization and Clear Sort"
)]
fn header_menu_offers_sort_and_customization(world: &mut BddWorld) {
    let rows = [
        "Sort Ascending",
        "Sort Descending",
        "Runtime Column Customization",
    ];
    expect::widget_enabled(world, &rows, true);
    expect::text_shown(world, &["Clear Sort"]);
}

#[then("Best Fit (all columns) is checked")]
fn best_fit_all_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Best Fit (all columns)"], true);
}

#[then("Best Fit is disabled")]
fn best_fit_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Best Fit"], false);
}

#[then("custom and instance property commands are shown")]
fn custom_and_instance_property_commands_shown(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Add Custom iProperty Columns",
            "Add Instance Property Columns",
        ],
    );
}

#[when("I choose Import at the bottom of the window")]
fn choose_import_footer(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Import");
}

fn chooser_is_open(world: &BddWorld, title: &str, button: &str) {
    let window = wait_for_widget(world, title);
    assert!(window.modal, "{title:?} must wait for an answer");
    expect::field_value(world, "Files of type", "XML Files (*.xml)");
    expect::text_shown(world, &[button]);
}

#[then("an Import BOM customization file chooser opens filtered to XML files")]
fn import_xml_chooser_opens(world: &mut BddWorld) {
    chooser_is_open(world, "Import BOM Customization", "Open");
}

#[when("I choose Export at the bottom of the window")]
fn choose_export_footer(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Export");
}

#[then("an Export BOM customization save chooser opens filtered to XML files")]
fn export_xml_chooser_opens(world: &mut BddWorld) {
    chooser_is_open(world, "Export BOM Customization", "Save");
}
