// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/sheets/sheets.feature` (#4301).

mod edit_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        activate_sheet_wire, add_sheet_wire, assert_widget_absent, click_widget_live,
        ensure_drawing_document, list_sheets, record_wire, refresh_drawing_state,
        right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{SetTitleBlockArgs, SheetInfo};

pub(super) fn active_sheet(world: &BddWorld) -> SheetInfo {
    list_sheets(world)
        .into_iter()
        .find(|s| s.active)
        .expect("expected an active drawing sheet")
}

pub(super) fn open_sheet_context_menu(world: &mut BddWorld, sheet_name: &str) {
    ensure_drawing_document(world);
    let _ = right_click_widget_live(world, sheet_name);
}

pub(super) fn open_edit_sheet_for_active(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let name = active_sheet(world).name;
    let _ = right_click_widget_live(world, &name);
    let _ = click_widget_live(world, "Edit Sheet");
    let _ = wait_for_widget(world, "Edit Sheet");
    world.drawing.active_dialog = Some("Edit Sheet".into());
}

pub(super) fn select_edit_sheet_size(world: &mut BddWorld, size_label: &str) {
    let _ = click_widget_live(world, "Size");
    let _ = click_widget_live(world, size_label);
}

pub(super) fn confirm_edit_sheet_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Edit Sheet");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

pub(super) fn ensure_two_sheets_active_first(world: &mut BddWorld) {
    ensure_drawing_document(world);
    if list_sheets(world).len() < 2 {
        add_sheet_wire(world, "Sheet:2", "a4");
    }
    let updated = list_sheets(world);
    if let Some(first) = updated.first() {
        activate_sheet_wire(world, &first.name);
    }
}

pub(super) fn set_title_block_location_wire(world: &mut BddWorld, location: &str) {
    ensure_drawing_document(world);
    let sheet = active_sheet(world).name;
    record_wire(world, "drawing.setTitleBlock");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_title_block(&SetTitleBlockArgs {
            sheet,
            location: location.into(),
        })
        .expect("drawing.setTitleBlock should succeed");
    refresh_drawing_state(world);
}
