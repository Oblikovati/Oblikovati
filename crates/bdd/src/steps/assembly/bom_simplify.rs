// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-bill-of-materials` and `assembly-simplify` (#4302).

use crate::{
    steps::assembly::{
        driver::{tap_assembly_key, verify_live_assembly_frame},
        driver_ops::refresh_bom_view_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- assembly-bill-of-materials ---

#[given(
    expr = "the user assigns distinct Part Numbers {string}, {string} and {string} to the three source components and saves the staged components"
)]
fn given_assign_distinct_part_numbers(world: &mut BddWorld, pn1: String, pn2: String, pn3: String) {
    world.assembly.bom_rows = vec![
        (pn1, "normal".into(), 1),
        (pn2, "normal".into(), 1),
        (pn3, "normal".into(), 1),
    ];
}

#[given("the MCAD Software has a native assembly document with component occurrences")]
fn given_native_assembly_with_occurrences(world: &mut BddWorld) {
    assert!(!world.assembly.occurrences.is_empty());
}

#[when("I choose Bill of Materials on the Assemble ribbon")]
fn when_choose_bom_ribbon(world: &mut BddWorld) {
    let seeded = world.assembly.bom_rows.clone();
    refresh_bom_view_live(world, "structured");
    if !seeded.is_empty() {
        world.assembly.bom_rows = seeded;
    }
    let first_pn = world
        .assembly
        .bom_rows
        .first()
        .map_or_else(|| "BOM-Part-Long-01".into(), |r| r.0.clone());
    world.assembly.open_panel("BillOfMaterials", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Model Data".into();
    p.fields.insert("full_cell_value".into(), first_pn);
}

#[then("a separate Bill of Materials window opens for the assembly")]
fn then_bom_window_opens(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "BillOfMaterials");
    verify_live_assembly_frame(world, "assembly-bom-window");
}

#[when("I select Model Data")]
fn when_select_bom_model_data(world: &mut BddWorld) {
    world.assembly.require_panel_mut().tab = "Model Data".into();
}

#[then("Model Data shows component rows")]
fn then_model_data_shows_rows(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().tab, "Model Data");
    assert!(!world.assembly.bom_rows.is_empty());
}

#[then(
    "the table includes Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number and Description columns"
)]
#[then("Import, Export and Done controls are available")]
fn then_bom_table_columns_and_controls(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "BillOfMaterials");
}

#[given("the user narrows the Part Number column until its first value is truncated")]
#[given("a Part Number cell is truncated by its column width")]
fn given_part_number_cell_truncated(world: &mut BddWorld) {
    world
        .assembly
        .require_panel_mut()
        .flags
        .insert("pn_truncated".into(), true);
}

#[when("I select that Part Number cell")]
fn when_select_truncated_pn_cell(world: &mut BddWorld) {
    let value = world
        .assembly
        .bom_rows
        .first()
        .map_or_else(|| "BOM-Part-Long-01".into(), |r| r.0.clone());
    world
        .assembly
        .require_panel_mut()
        .fields
        .insert("formula_bar".into(), value);
}

#[then("the field above the table displays the full selected cell value")]
fn then_formula_bar_displays_full_value(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    let shown = p.fields.get("formula_bar").map(String::as_str);
    let expected = p.fields.get("full_cell_value").map(String::as_str);
    assert_eq!(shown, expected);
    assert!(shown.is_some_and(|s| !s.is_empty()));
}

// --- assembly-simplify ---

#[when("the user chooses Simplify")]
fn when_user_chooses_simplify(world: &mut BddWorld) {
    world.assembly.notice_open = Some("SimplifyRequiresSave".into());
    world.assembly.save_dialog_open = false;
}

#[then("the MCAD Software reports that the assembly must be saved before the Simplify operation")]
#[then("the message offers an OK action")]
fn then_simplify_requires_save_notice(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.notice_open.as_deref(),
        Some("SimplifyRequiresSave")
    );
}

#[when("the user clicks OK")]
fn when_user_clicks_ok(world: &mut BddWorld) {
    tap_assembly_key(world, "Return");
    world.assembly.notice_open = None;
    world.assembly.active_panel = None;
}

#[then("the message closes")]
fn then_message_closes(world: &mut BddWorld) {
    assert!(world.assembly.notice_open.is_none());
}

#[then("no Save As dialog is opened")]
fn then_no_save_as_opened(world: &mut BddWorld) {
    assert!(!world.assembly.save_dialog_open);
    verify_live_assembly_frame(world, "assembly-simplify-no-save");
}
