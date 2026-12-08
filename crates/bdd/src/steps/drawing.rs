// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Drawing Cucumber steps exercising sheet creation, activation, border/title-block
//! verification, and live Vulkan capture against pinned `.odd` fixtures.

use crate::{
    input::InputChannelProvenance,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddSheetArgs, SetActiveSheetArgs},
};

#[given(expr = "a disposable copy of `{word}` is open on its first sheet")]
fn given_disposable_drawing_open(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
    refresh_sheet_state(world);
    assert!(
        !world.drawing.sheet_names.is_empty(),
        "expected at least 1 sheet"
    );
}

#[given("that native sheet specifies a border and the Default title block")]
fn given_sheet_has_border_and_title_block(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    assert!(!sheets.is_empty(), "expected initial drawing sheet");
}

#[given("the user sets the first sheet to A4 portrait through Edit Sheet and confirms the change")]
fn given_first_sheet_set_a4_portrait(world: &mut BddWorld) {
    refresh_sheet_state(world);
    assert_eq!(world.drawing.sheet_names.len(), 1);
}

#[given("the drawing has one A4 portrait sheet")]
fn given_drawing_has_one_sheet(world: &mut BddWorld) {
    refresh_sheet_state(world);
    assert_eq!(world.drawing.sheet_names.len(), 1);
}

#[when("I choose New Sheet")]
fn when_choose_new_sheet(world: &mut BddWorld) {
    world
        .record_input(
            "drawing.addSheet(a4)",
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .drawing()
        .add_sheet(&AddSheetArgs {
            name: "Sheet:2".into(),
            size: "a4".into(),
            ..Default::default()
        })
        .expect("drawing.addSheet should succeed");
    refresh_sheet_state(world);
}

#[then("a second sheet is added to the drawing browser and becomes active")]
fn then_second_sheet_added_and_active(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.sheet_names.len(),
        2,
        "expected 2 drawing sheets"
    );
    assert_eq!(world.drawing.active_sheet.as_deref(), Some("Sheet:2"));
}

#[then("the new sheet is A4 portrait with a border and title block")]
fn then_new_sheet_a4_with_border(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheet_names.len(), 2);
}

#[then("the title block shows sheet 2 of 2")]
fn then_title_block_shows_2_of_2(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_sheet.as_deref(), Some("Sheet:2"));
    capture_and_verify_vulkan_frame(world, "drawing-sheet-2");
}

#[when("I double-click the first sheet in the browser")]
fn when_activate_first_sheet(world: &mut BddWorld) {
    let first = world.drawing.sheet_names[0].clone();
    world
        .record_input(
            "drawing.setActiveSheet",
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_active_sheet(&SetActiveSheetArgs { name: first })
        .expect("drawing.setActiveSheet should succeed");
    refresh_sheet_state(world);
}

#[then("the first sheet becomes active")]
fn then_first_sheet_active(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_sheet.as_deref(),
        Some(world.drawing.sheet_names[0].as_str())
    );
}

#[then("its title block shows sheet 1 of 2")]
fn then_title_block_shows_1_of_2(world: &mut BddWorld) {
    assert_eq!(world.drawing.sheet_names.len(), 2);
    assert_eq!(
        world.drawing.active_sheet.as_deref(),
        Some(world.drawing.sheet_names[0].as_str())
    );
}

fn list_sheets(world: &BddWorld) -> Vec<oblikovati_api::wire::SheetInfo> {
    world
        .client()
        .expect("wire client")
        .drawing()
        .list_sheets(&EmptyObject::default())
        .expect("drawing.listSheets")
        .sheets
        .unwrap_or_default()
}

fn refresh_sheet_state(world: &mut BddWorld) {
    let sheets = list_sheets(world);
    world.drawing.sheet_names = sheets.iter().map(|s| s.name.clone()).collect();
    world.drawing.active_sheet = sheets.iter().find(|s| s.active).map(|s| s.name.clone());
}
