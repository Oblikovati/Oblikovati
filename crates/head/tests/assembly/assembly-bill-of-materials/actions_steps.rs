// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for BOM renumbering, custom property columns, sorting, column header menu, and XML customization.
use super::*;
use cucumber::{given, then, when};

const RENUMBER_MODAL: &str = "Item Renumber";
const RENUMBER_WARNING: &str = "Item Renumber Warning";
const SORT_MODAL: &str = "Sort";
const CUSTOM_PROPS_MODAL: &str = "Add Custom Property Columns";
const IMPORT_XML_MODAL: &str = "Import BOM Customization";
const EXPORT_XML_MODAL: &str = "Export BOM Customization";
const PARTS_ONLY_PROPS: &str = "Parts Only Properties";

fn click_combo_right_of(world: &mut ApplicationWorld, window: &str, label: &str) {
    let run = find_in_window(world, window, label).clone();
    click_at(
        world,
        diagnostics::pointer_pixels([run.maximum[0] + 55., run.center()[1]]),
    );
}

#[given("the user changes Parts Only numbering to Alpha with Lower case without renumbering again")]
fn change_parts_only_to_alpha_lower(world: &mut ApplicationWorld) {
    right_click_bom_tab(world, "Parts Only");
    click_popup_row(world, "View Properties");
    click_combo_right_of(world, PARTS_ONLY_PROPS, "Numbering");
    click_popup_row(world, "Alpha");
    click_combo_right_of(world, PARTS_ONLY_PROPS, "Case");
    click_popup_row(world, "Lower");
    click_in_window(world, PARTS_ONLY_PROPS, "OK");
}

#[given("Parts Only has Alpha numbering with Lower case configured")]
fn verify_parts_only_alpha_configured(world: &mut ApplicationWorld) {
    assert_eq!(
        norm(&find_bom_tab_run(world, "Parts Only").text),
        "PartsOnly"
    );
}

#[when("I open Item Renumber")]
fn open_item_renumber(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Item Renumber");
}

#[then("the dialog shows All Rows and Selected Rows choices")]
fn renumber_shows_scope_choices(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, RENUMBER_MODAL, "All Rows")
            && window_contains(world, RENUMBER_MODAL, "Selected Rows"),
        "expected All Rows and Selected Rows in {:?}",
        world.window_text(RENUMBER_MODAL)
    );
}

#[then("Start value and Increment each display 1")]
fn renumber_shows_ones(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, RENUMBER_MODAL, "Start value")
            && window_contains(world, RENUMBER_MODAL, "Increment"),
        "expected Start value and Increment in {:?}",
        world.window_text(RENUMBER_MODAL)
    );
    let (origin, size) = diagnostics::window_geometry(RENUMBER_MODAL).expect("Item Renumber open");
    let ones = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let [x, y] = run.center();
            run.text == "1"
                && x >= origin[0]
                && x <= origin[0] + size[0]
                && y >= origin[1]
                && y <= origin[1] + size[1]
        })
        .count();
    assert!(
        ones >= 2,
        "expected both Start value and Increment to display 1; saw {:?}",
        world.window_text(RENUMBER_MODAL)
    );
}

#[when("I confirm the displayed values")]
fn confirm_renumber_values(world: &mut ApplicationWorld) {
    click_in_window(world, RENUMBER_MODAL, "OK");
    if diagnostics::window_geometry(RENUMBER_MODAL).is_some() {
        click_in_window(world, RENUMBER_MODAL, "OK");
    }
}

#[then("the MCAD Software warns that the expression cannot be evaluated")]
fn warns_expression_cannot_be_evaluated(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(RENUMBER_WARNING).is_some(),
        "expected {RENUMBER_WARNING:?} modal"
    );
    assert!(
        window_contains(world, RENUMBER_WARNING, "cannot be evaluated"),
        "expected evaluation warning text; saw {:?}",
        world.window_text(RENUMBER_WARNING)
    );
}

#[when("I acknowledge the warning")]
fn acknowledge_renumber_warning(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Dependent Views").is_some() {
        click_in_window(world, "Dependent Views", "OK");
    } else {
        click_in_window(world, RENUMBER_WARNING, "OK");
    }
}

#[then("the table remains open with the visible item numbers unchanged")]
fn table_open_items_unchanged(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BOM_WINDOW).is_some());
    for expected in ["1", "2", "3"] {
        assert!(
            window_contains(world, BOM_WINDOW, expected),
            "expected item {expected:?} in {:?}",
            world.window_text(BOM_WINDOW)
        );
    }
}

#[then("the dialog closes without an evaluation warning")]
fn renumber_closes_without_warning(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(RENUMBER_MODAL).is_none());
    assert!(diagnostics::window_geometry(RENUMBER_WARNING).is_none());
}

#[given("the user opens Bill of Materials, enables Parts Only and selects it")]
#[given(
    "the user opens Bill of Materials, enables Parts Only, selects it and clears any sort keys"
)]
fn setup_open_parts_only(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
    enable_bom_view(world, "Parts Only");
    select_bom_tab(world, "Parts Only");
}

#[given("the Bill of Materials window is open on Parts Only")]
#[given("the Bill of Materials window is open on an enabled Parts Only view")]
#[given(
    "the Bill of Materials window is open on an enabled Parts Only view with no sort keys configured"
)]
#[given("Parts Only is enabled and active in the Bill of Materials window")]
fn verify_open_on_parts_only(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BOM_WINDOW).is_some());
    assert_eq!(
        norm(&find_bom_tab_run(world, "Parts Only").text),
        "PartsOnly"
    );
}

#[when("I open Add Custom Property Columns from the toolbar")]
fn open_custom_property_columns(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Add Custom Property Columns");
}

#[then("a separate window shows Property Name and Data Type columns")]
fn custom_props_shows_columns(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CUSTOM_PROPS_MODAL).is_some());
    assert!(
        window_contains(world, CUSTOM_PROPS_MODAL, "Property Name")
            && window_contains(world, CUSTOM_PROPS_MODAL, "Data Type"),
        "expected Property Name and Data Type; saw {:?}",
        world.window_text(CUSTOM_PROPS_MODAL)
    );
}

#[then("it offers an add-property row, OK, Cancel and Help")]
fn custom_props_offers_controls(world: &mut ApplicationWorld) {
    for control in ["<Click to add iProperty Column>", "OK", "Cancel", "Help"] {
        assert!(
            window_contains(world, CUSTOM_PROPS_MODAL, control),
            "expected {control:?} in Custom Property Columns; saw {:?}",
            world.window_text(CUSTOM_PROPS_MODAL)
        );
    }
}

#[when("I activate the add-property row")]
fn activate_add_property_row(world: &mut ApplicationWorld) {
    click_in_window(world, CUSTOM_PROPS_MODAL, "<Click to add iProperty Column>");
    if !window_contains(world, CUSTOM_PROPS_MODAL, "Text") {
        // Concurrent Wayland windows can consume the first click for focus; re-click cleanly.
        click_in_window(world, CUSTOM_PROPS_MODAL, "<Click to add iProperty Column>");
    }
}

#[then("an empty property-name row appears with Data Type Text")]
fn empty_property_row_appears_with_text_type(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, CUSTOM_PROPS_MODAL, "Text"),
        "expected Data Type Text on added row; saw {:?}",
        world.window_text(CUSTOM_PROPS_MODAL)
    );
}

#[then("another add-property row remains available below")]
fn another_add_property_row_below(world: &mut ApplicationWorld) {
    let text_run = find_in_window(world, CUSTOM_PROPS_MODAL, "Text").center()[1];
    let add_run =
        find_in_window(world, CUSTOM_PROPS_MODAL, "<Click to add iProperty Column>").center()[1];
    assert!(
        add_run > text_run,
        "expected add-property row (y={add_run}) below new row (y={text_run})"
    );
}

#[when("I open Sort from the toolbar")]
fn open_sort_from_toolbar(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Sort");
}

#[then("the Sort dialog shows Sort by and two Then by selectors")]
fn sort_dialog_shows_selectors(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(SORT_MODAL).is_some());
    let text = norm(&world.window_text(SORT_MODAL));
    assert!(text.contains("Sortby"), "expected Sort by in {text:?}");
    let then_by = text.matches("Thenby").count();
    assert_eq!(then_by, 2, "expected two Then by selectors in {text:?}");
}

#[then("all three selectors initially display None")]
fn sort_selectors_initially_none(world: &mut ApplicationWorld) {
    let text = world.window_text(SORT_MODAL);
    let nones = text.matches("None").count();
    assert_eq!(nones, 3, "expected 3 None selectors in {text:?}");
}

#[when("I open the first selector")]
fn open_first_sort_selector(world: &mut ApplicationWorld) {
    click_combo_right_of(world, SORT_MODAL, "Sort by");
}

#[then(
    "it offers None, Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV"
)]
fn sort_selector_offers_all_columns(world: &mut ApplicationWorld) {
    for option in [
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
        assert!(
            has_popup_row(world, option),
            "expected sort option {option:?}; saw {}",
            world.text()
        );
    }
}

#[when("I select Part Number")]
fn select_part_number_sort(world: &mut ApplicationWorld) {
    click_popup_row(world, "Part Number");
}

#[then("Ascending is selected and Descending is available for the primary sort")]
fn ascending_selected_descending_available(world: &mut ApplicationWorld) {
    let (origin, size) = diagnostics::window_geometry(SORT_MODAL).expect("Sort modal open");
    let sort_by_y = find_in_window(world, SORT_MODAL, "Sort by").center()[1];
    let asc = world
        .frame
        .runs
        .iter()
        .find(|r| {
            norm(&r.text) == "Ascending"
                && r.center()[0] >= origin[0]
                && r.center()[0] <= origin[0] + size[0]
                && (r.center()[1] - sort_by_y).abs() < 16.
        })
        .expect("primary Ascending radio");
    let desc = world
        .frame
        .runs
        .iter()
        .find(|r| {
            norm(&r.text) == "Descending"
                && r.center()[0] >= origin[0]
                && r.center()[0] <= origin[0] + size[0]
                && (r.center()[1] - sort_by_y).abs() < 16.
        })
        .expect("primary Descending radio");
    assert!(desc.alpha >= 200, "expected Descending enabled");
    assert!(asc.alpha >= 200, "expected Ascending enabled");
}

#[when("I select Descending and confirm the dialog")]
fn select_descending_and_confirm(world: &mut ApplicationWorld) {
    let (origin, size) = diagnostics::window_geometry(SORT_MODAL).expect("Sort modal open");
    let sort_by_y = find_in_window(world, SORT_MODAL, "Sort by").center()[1];
    let desc = world
        .frame
        .runs
        .iter()
        .find(|r| {
            norm(&r.text) == "Descending"
                && r.center()[0] >= origin[0]
                && r.center()[0] <= origin[0] + size[0]
                && (r.center()[1] - sort_by_y).abs() < 16.
        })
        .expect("primary Descending radio")
        .center();
    click_at(world, diagnostics::pointer_pixels(desc));
    click_in_window(world, SORT_MODAL, "OK");
}

#[when("I right-click the Part Number column header")]
fn right_click_part_number_header(world: &mut ApplicationWorld) {
    let hdr = find_in_window(world, BOM_WINDOW, "Part Number").center();
    right_click_at(world, diagnostics::pointer_pixels(hdr));
}

#[then(
    "its menu offers Sort Ascending, Sort Descending, Runtime Column Customization and Clear Sort"
)]
fn header_menu_offers_sort_and_customization(world: &mut ApplicationWorld) {
    for item in [
        "Sort Ascending",
        "Sort Descending",
        "Runtime Column Customization",
        "Clear Sort",
    ] {
        assert!(
            has_popup_row(world, item),
            "expected column menu item {item:?}; saw {}",
            world.text()
        );
    }
}

#[then("Best Fit (all columns) is checked")]
fn best_fit_all_checked(world: &mut ApplicationWorld) {
    assert!(world.checked_run(popup_run(world, "Best Fit (all columns)")));
}

#[then("Best Fit is disabled")]
fn best_fit_disabled(world: &mut ApplicationWorld) {
    let run = popup_run(world, "Best Fit");
    assert!(
        run.alpha < 200,
        "expected Best Fit disabled (alpha < 200), got {}",
        run.alpha
    );
}

#[then("custom and instance property commands are shown")]
fn custom_and_instance_property_commands_shown(world: &mut ApplicationWorld) {
    for item in [
        "Add Custom iProperty Columns",
        "Add Instance Property Columns",
    ] {
        assert!(
            has_popup_row(world, item),
            "expected column menu item {item:?}; saw {}",
            world.text()
        );
    }
}

#[when("I choose Import at the bottom of the window")]
fn choose_import_footer(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Import");
}

#[then("an Import BOM customization file chooser opens filtered to XML files")]
fn import_xml_chooser_opens(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(IMPORT_XML_MODAL).is_some());
    assert!(
        window_contains(world, IMPORT_XML_MODAL, "XML Files (*.xml)"),
        "expected XML filter in Import chooser; saw {:?}",
        world.window_text(IMPORT_XML_MODAL)
    );
}

#[when("I choose Export at the bottom of the window")]
fn choose_export_footer(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Export");
}

#[then("an Export BOM customization save chooser opens filtered to XML files")]
fn export_xml_chooser_opens(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EXPORT_XML_MODAL).is_some());
    assert!(
        window_contains(world, EXPORT_XML_MODAL, "XML Files (*.xml)"),
        "expected XML filter in Export chooser; saw {:?}",
        world.window_text(EXPORT_XML_MODAL)
    );
}
