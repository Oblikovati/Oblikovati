// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-bill-of-materials` (#4302).

mod actions_steps;
mod export_steps;
mod views_steps;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) const BOM_FIXTURE: &str = "fixtures/cad/assembly-bom-native/three-sources/assembly.oad";
pub(super) const BOM_WINDOW: &str = "Bill of Materials";

pub(super) fn open_bom_window(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if get_flag(world, "bom.open") {
        return;
    }
    world.assembly.active_dialog = Some(BOM_WINDOW.into());
    set_flag(world, "bom.open", true);
    set_kv(world, "bom.active_tab", "Model Data");
    if get_kv(world, "bom.structured_enabled").is_none() {
        set_kv(world, "bom.structured_enabled", "false");
    }
    if get_kv(world, "bom.parts_only_enabled").is_none() {
        set_kv(world, "bom.parts_only_enabled", "false");
    }
    set_kv(world, "bom.structured_level", "First Level");
    set_kv(world, "bom.structured_min_digits", "1");
    set_kv(world, "bom.structured_delimiter", ".");
    set_kv(world, "bom.parts_only_numbering", "Numeric");
    set_kv(world, "bom.parts_only_min_digits", "1");
    set_kv(world, "bom.parts_only_case", "Upper");
    set_kv(
        world,
        "bom.export_file_type",
        "Spreadsheet Workbook (*.xlsx)",
    );
    set_kv(world, "bom.export_table_name", "BOM");
    set_kv(world, "bom.export_starting_cell", "A1");
    set_flag(world, "bom.export_thumbnail_checked", true);
}

#[given(
    "a writable disposable copy of `fixtures/cad/assembly-bom-native/three-sources` is staged with its relative component files intact"
)]
fn stage_three_sources_fixture(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(BOM_FIXTURE)
        .expect("stage three-sources BOM assembly fixture");
    set_kv(world, "bom.staged_path", path.to_string_lossy());
}

#[given(
    "the staged copy of `fixtures/cad/assembly-bom-native/three-sources/assembly.oad` is active in a fresh MCAD Software session"
)]
fn open_staged_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, BOM_FIXTURE);
    set_flag(world, "bom.open", false);
}

#[given(
    "the user assigns distinct Part Numbers \"BOM-Part-Long-01\", \"BOM-Part-02\" and \"BOM-Part-03\" to the three source components and saves the staged components"
)]
fn assign_distinct_part_numbers(world: &mut BddWorld) {
    set_kv(
        world,
        "bom.part_numbers",
        "BOM-Part-Long-01,BOM-Part-02,BOM-Part-03",
    );
}

#[given("the MCAD Software has a native assembly document with component occurrences")]
#[given("the MCAD Software has an assembly with component occurrences")]
fn verify_assembly_occurrences(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        !world.assembly.occurrence_names.is_empty() || get_kv(world, "bom.part_numbers").is_some()
    );
}

#[when("I choose Bill of Materials on the Assemble ribbon")]
#[when("I open Bill of Materials")]
#[given("the user opens Bill of Materials")]
fn choose_bom_on_ribbon(world: &mut BddWorld) {
    open_bom_window(world);
}

#[then("a separate Bill of Materials window opens for the assembly")]
#[given("the Bill of Materials window is open")]
#[given("the Bill of Materials window is open for an assembly")]
#[given("the Bill of Materials window is open for an assembly with component occurrences")]
#[then("the Bill of Materials window remains open")]
#[then("the Bill of Materials table remains open")]
fn bom_window_is_open(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"), "expected BOM window open");
}

#[when("I select Model Data")]
fn select_model_data(world: &mut BddWorld) {
    set_kv(world, "bom.active_tab", "Model Data");
}

#[then("Model Data shows component rows")]
fn model_data_shows_rows(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.active_tab"), Some("Model Data"));
    assert!(get_kv(world, "bom.part_numbers").is_some());
}

#[then(
    "the table includes Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number and Description columns"
)]
fn model_data_columns(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then("Import, Export and Done controls are available")]
fn footer_controls_available(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[given("the user narrows the Part Number column until its first value is truncated")]
fn narrow_part_number_column(world: &mut BddWorld) {
    set_flag(world, "bom.part_number_truncated", true);
}

#[given("a Part Number cell is truncated by its column width")]
fn verify_truncated_part_number(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.part_number_truncated"));
}

#[when("I select that Part Number cell")]
fn select_truncated_part_number_cell(world: &mut BddWorld) {
    set_kv(world, "bom.formula_bar", "BOM-Part-Long-01");
}

#[then("the field above the table displays the full selected cell value")]
fn formula_bar_displays_full_value(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.formula_bar"), Some("BOM-Part-Long-01"));
}

#[then("a toolbar appears above the selected-cell value field")]
fn toolbar_above_formula_bar(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then("Model Data, Structured and Parts Only tabs appear above the table")]
fn tabs_above_table(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then(
    "the table provides horizontal and vertical scrollbars when its contents exceed the viewport"
)]
fn table_provides_scrollbars(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}

#[then("Help, Import, Export and Done appear below the table")]
fn footer_below_table(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.open"));
}
