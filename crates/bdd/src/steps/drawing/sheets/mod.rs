// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/sheets/sheets.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        activate_sheet_wire, add_sheet_wire, ensure_drawing_document, list_sheets, record_wire,
        refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddSheetArgs, SetTitleBlockArgs};

pub(super) fn configure_active_sheet_meta(
    world: &mut BddWorld,
    size: &str,
    orientation: &str,
    height_mm: &str,
    width_mm: &str,
) {
    set_kv(world, "sheet.size", size);
    set_kv(world, "sheet.orientation", orientation);
    set_kv(world, "sheet.height", height_mm);
    set_kv(world, "sheet.width", width_mm);
}

pub(super) fn ensure_two_sheets_active_first(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let sheets = list_sheets(world);
    if sheets.len() < 2 {
        add_sheet_wire(world, "Sheet:2", "a4");
    }
    let updated = list_sheets(world);
    if let Some(first) = updated.first() {
        activate_sheet_wire(world, &first.name);
    }
}

pub(super) fn add_custom_sheet_wire(
    world: &mut BddWorld,
    name: &str,
    size: &str,
    orientation: &str,
    width_mm: f64,
    height_mm: f64,
) {
    ensure_drawing_document(world);
    record_wire(world, "drawing.addSheet");
    let _ = world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: name.into(),
            size: size.into(),
            orientation: orientation.into(),
            width_mm,
            height_mm,
        });
    refresh_drawing_state(world);
}

pub(super) fn set_title_block_location_wire(world: &mut BddWorld, location: &str) {
    ensure_drawing_document(world);
    let sheet = world.drawing.active_sheet.clone().unwrap_or_default();
    record_wire(world, "drawing.setTitleBlock");
    let _ = world
        .client()
        .expect("wire client")
        .drawing()
        .set_title_block(&SetTitleBlockArgs {
            sheet,
            location: location.into(),
        });
    refresh_drawing_state(world);
    set_kv(world, "sheet.title_block_location", location);
}

pub(super) fn open_edit_sheet_dialog(world: &mut BddWorld) {
    ensure_drawing_document(world);
    world.drawing.active_dialog = Some("Edit Sheet".into());
    set_flag(world, "edit_sheet.open", true);
}
