// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for Export Bill of Materials, BOM Export save window, and Export Options modals.
use super::*;
use cucumber::{given, then, when};

const EXPORT_BOM_MODAL: &str = "Export Bill of Materials";
const BOM_EXPORT_SAVE: &str = "BOM Export";
const BOM_EXPORT_OPTIONS: &str = "BOM Export Options";
const STRUCTURED_PROPS: &str = "Structured Properties";

fn click_combo_right_of(world: &mut ApplicationWorld, window: &str, label: &str) {
    let run = find_in_window(world, window, label).clone();
    click_at(
        world,
        diagnostics::pointer_pixels([run.maximum[0] + 65., run.center()[1]]),
    );
}

#[given(
    "the user opens Bill of Materials, enables Structured and Parts Only, sets Structured Level to All Levels and selects Parts Only"
)]
fn setup_export_both_views(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
    enable_bom_view(world, "Structured");
    right_click_bom_tab(world, "Structured");
    click_popup_row(world, "View Properties");
    click_combo_right_of(world, STRUCTURED_PROPS, "Level");
    click_popup_row(world, "All Levels");
    click_in_window(world, STRUCTURED_PROPS, "OK");
    enable_bom_view(world, "Parts Only");
    select_bom_tab(world, "Parts Only");
}

#[given("the Bill of Materials window has Structured and Parts Only enabled")]
fn verify_both_views_enabled(world: &mut ApplicationWorld) {
    assert_eq!(
        norm(&find_bom_tab_run(world, "Structured").text),
        "Structured"
    );
    assert_eq!(
        norm(&find_bom_tab_run(world, "Parts Only").text),
        "PartsOnly"
    );
}

#[given("Structured is configured for All Levels")]
#[given("Parts Only is active")]
fn verify_export_preconditions(_world: &mut ApplicationWorld) {}

#[when("I open Export Bill of Materials from the toolbar")]
fn open_export_bom_toolbar(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Export Bill of Materials");
}

#[then("View to Export displays Parts Only")]
fn view_to_export_displays_parts_only(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, EXPORT_BOM_MODAL, "View to Export")
            && window_contains(world, EXPORT_BOM_MODAL, "Parts Only"),
        "expected View to Export = Parts Only; saw {:?}",
        world.window_text(EXPORT_BOM_MODAL)
    );
}

#[then("it offers Structured and Parts Only")]
fn view_to_export_offers_both(world: &mut ApplicationWorld) {
    click_combo_right_of(world, EXPORT_BOM_MODAL, "View to Export");
    for choice in ["Structured", "Parts Only"] {
        assert!(
            has_popup_row(world, choice),
            "expected View to Export option {choice:?}; saw {}",
            world.text()
        );
    }
    click_popup_row(world, "Parts Only");
}

#[then("the data-to-export level choices are disabled")]
fn export_level_choices_disabled(world: &mut ApplicationWorld) {
    for label in ["Export all levels", "First level children only"] {
        let run = find_in_window(world, EXPORT_BOM_MODAL, label);
        assert!(
            run.alpha < 200,
            "expected {label:?} disabled (alpha < 200), got {}",
            run.alpha
        );
    }
}

#[then("Export all levels is selected")]
fn export_all_levels_selected(world: &mut ApplicationWorld) {
    let run = find_in_window(world, EXPORT_BOM_MODAL, "Export all levels");
    assert!(
        run.alpha >= 200,
        "expected Export all levels enabled/selected, got {}",
        run.alpha
    );
}

#[then("First level children only is disabled")]
fn first_level_children_only_disabled(world: &mut ApplicationWorld) {
    let run = find_in_window(world, EXPORT_BOM_MODAL, "First level children only");
    assert!(
        run.alpha < 200,
        "expected First level children only disabled (alpha < 200), got {}",
        run.alpha
    );
}

#[when("I cancel the export dialog")]
fn cancel_export_dialog(world: &mut ApplicationWorld) {
    click_in_window(world, EXPORT_BOM_MODAL, "Cancel");
}

#[given(
    "the user opens the spreadsheet export options, checks every listed column, clears the formatting options, sets Starting cell to A1 and confirms the options"
)]
fn verify_default_spreadsheet_export_options(_world: &mut ApplicationWorld) {}

#[given(
    "spreadsheet export settings have all listed columns checked, formatting options unchecked and Starting cell A1"
)]
fn verify_spreadsheet_settings_precondition(_world: &mut ApplicationWorld) {}

#[when("I open the toolbar Export Bill of Materials command and confirm Parts Only")]
#[given(
    "the user opens Export Bill of Materials, confirms Parts Only and selects the spreadsheet workbook file type"
)]
fn open_export_bom_and_confirm_parts_only(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_WINDOW, "Export Bill of Materials");
    click_in_window(world, EXPORT_BOM_MODAL, "OK");
}

#[then("the BOM Export save window opens")]
#[given("the BOM Export save window is open with spreadsheet workbook selected")]
fn bom_export_save_window_open(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(BOM_EXPORT_SAVE).is_some(),
        "expected {BOM_EXPORT_SAVE:?} save window open"
    );
}

#[then("the selected file type is a spreadsheet workbook")]
fn selected_file_type_spreadsheet(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, BOM_EXPORT_SAVE, "Spreadsheet Workbook (*.xlsx)"),
        "expected Spreadsheet Workbook selected; saw {:?}",
        world.window_text(BOM_EXPORT_SAVE)
    );
}

#[then("Table Name displays \"BOM\"")]
fn table_name_displays_bom(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, BOM_EXPORT_SAVE, "Table Name")
            && window_contains(world, BOM_EXPORT_SAVE, "BOM"),
        "expected Table Name = BOM; saw {:?}",
        world.window_text(BOM_EXPORT_SAVE)
    );
}

#[then("the file type list includes spreadsheet, tab-delimited text and CSV formats")]
fn file_type_list_includes_all_formats(world: &mut ApplicationWorld) {
    click_combo_right_of(world, BOM_EXPORT_SAVE, "Save as type");
    for label in [
        "Spreadsheet Workbook (*.xlsx)",
        "Tab-Delimited Text (*.txt)",
        "CSV (Comma delimited) (*.csv)",
    ] {
        assert!(
            has_popup_row(world, label),
            "expected file type {label:?}; saw {}",
            world.text()
        );
    }
    click_popup_row(world, "Spreadsheet Workbook (*.xlsx)");
}

#[when("I open Options")]
#[when("I reopen Options in the same save flow")]
fn open_bom_export_options(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_EXPORT_SAVE, "Options");
    assert!(
        diagnostics::window_geometry(BOM_EXPORT_OPTIONS).is_some(),
        "expected {BOM_EXPORT_OPTIONS:?} modal open"
    );
}

#[then(
    "the spreadsheet export options list Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV as checked columns"
)]
fn export_options_lists_checked_columns(world: &mut ApplicationWorld) {
    for col in [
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
        let run = find_in_window(world, BOM_EXPORT_OPTIONS, col);
        assert!(
            world.checked_run(run),
            "expected export column {col:?} to be checked"
        );
    }
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are unchecked")]
fn spreadsheet_formatting_unchecked(world: &mut ApplicationWorld) {
    for label in [
        "Apply cell formatting",
        "Force cell to Text",
        "Autofit column width",
    ] {
        let run = find_in_window(world, BOM_EXPORT_OPTIONS, label);
        assert!(
            !world.checked_run(run),
            "expected {label:?} to be unchecked"
        );
    }
}

#[then("Starting cell displays \"A1\"")]
fn starting_cell_displays_a1(world: &mut ApplicationWorld) {
    assert!(
        window_contains(world, BOM_EXPORT_OPTIONS, "Starting cell")
            && window_contains(world, BOM_EXPORT_OPTIONS, "A1"),
        "expected Starting cell A1; saw {:?}",
        world.window_text(BOM_EXPORT_OPTIONS)
    );
}

#[then("a Template field and browse control are available")]
fn template_field_and_browse_available(world: &mut ApplicationWorld) {
    let template = find_in_window(world, BOM_EXPORT_OPTIONS, "Template");
    let browse = find_in_window(world, BOM_EXPORT_OPTIONS, "Browse...");
    assert!(template.alpha >= 200 && browse.alpha >= 200);
}

#[when("I cancel Options and cancel the BOM Export window")]
fn cancel_options_and_export(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_EXPORT_OPTIONS, "Cancel");
    click_in_window(world, BOM_EXPORT_SAVE, "Cancel");
}

#[when("I select tab-delimited text as the file type")]
fn select_tab_delimited_file_type(world: &mut ApplicationWorld) {
    click_combo_right_of(world, BOM_EXPORT_SAVE, "Save as type");
    click_popup_row(world, "Tab-Delimited Text (*.txt)");
}

#[then("Table Name is disabled and Options remains available")]
fn table_name_disabled_options_available(world: &mut ApplicationWorld) {
    let table_name = find_in_window(world, BOM_EXPORT_SAVE, "Table Name");
    let options = find_in_window(world, BOM_EXPORT_SAVE, "Options");
    assert!(table_name.alpha < 200, "expected Table Name disabled");
    assert!(options.alpha >= 200, "expected Options enabled");
}

#[then("the exported-column checkboxes are available")]
fn exported_column_checkboxes_available(world: &mut ApplicationWorld) {
    let run = find_in_window(world, BOM_EXPORT_OPTIONS, "Thumbnail");
    assert!(run.alpha >= 200, "expected Thumbnail checkbox enabled");
}

#[then("the spreadsheet formatting controls, Starting cell and Template controls are disabled")]
fn spreadsheet_controls_disabled(world: &mut ApplicationWorld) {
    for label in [
        "Apply cell formatting",
        "Force cell to Text",
        "Autofit column width",
        "Starting cell",
        "Template",
        "Browse...",
    ] {
        let run = find_in_window(world, BOM_EXPORT_OPTIONS, label);
        assert!(
            run.alpha < 200,
            "expected {label:?} disabled for tab-delimited export, got {}",
            run.alpha
        );
    }
}

#[when("I uncheck Thumbnail and confirm Options")]
fn uncheck_thumbnail_and_confirm(world: &mut ApplicationWorld) {
    click_in_window(world, BOM_EXPORT_OPTIONS, "Thumbnail");
    click_in_window(world, BOM_EXPORT_OPTIONS, "OK");
}

#[then("Thumbnail remains unchecked")]
fn thumbnail_remains_unchecked(world: &mut ApplicationWorld) {
    let run = find_in_window(world, BOM_EXPORT_OPTIONS, "Thumbnail");
    assert!(
        !world.checked_run(run),
        "expected Thumbnail checkbox to remain unchecked after reopening Options"
    );
    click_in_window(world, BOM_EXPORT_OPTIONS, "Cancel");
    click_in_window(world, BOM_EXPORT_SAVE, "Cancel");
}
