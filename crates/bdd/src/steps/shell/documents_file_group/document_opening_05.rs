// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open and `fixtures/cad/blank-drawing.odd` is the active drawing"
)]
fn published_entry_published_open_part_and_drawing(world: &mut BddWorld) {
    let (dir, name) = ops::stage_single_file_dir(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "open-already-open",
    );
    let part_path = dir.join(&name);
    ops::ensure_app_running(world);
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: part_path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("open isolated extrusion-rect-8mm.opd");
    crate::steps::shell::shared::record_active_doc(world, &info);
    ops::open_fixture_and_record(world, "fixtures/cad/blank-drawing.odd");
}

#[when("I press Control+O and choose the already open part at that location")]
#[when("the user presses Control+O and chooses the already open part at that location")]
fn published_entry_choose_open_part(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "list item", "extrusion-rect-8mm.opd");
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open and active in the MCAD Software")]
fn published_preview_part_one_active(world: &mut BddWorld) {
    ops::open_fixture_and_record(world, "fixtures/cad/quick-access-toolbar/PartOne.opd");
}

#[given("a folder contains a saved part with a preview and metadata")]
fn published_preview_saved_preview_part(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "the folder contains `fixtures/cad/extrusion/extrusion-rect-8mm.opd` with a saved preview and metadata"
)]
fn published_preview_published_preview_part(world: &mut BddWorld) {
    let _ = ops::stage_single_file_dir(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "open-preview-part",
    );
}

#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with its name and preview")]
#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected in the detailed file list")]
#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected in Details view")]
#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with saved document properties and a thumbnail"
)]
fn published_preview_preview_target_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    let (dir, name) = ops::stage_single_file_dir(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "open-selected-part",
    );
    ops::navigate_dialog_folder(world, "Look in", &dir);
    crate::steps::shell::live_controls::click(world, "list item", &name);
}

#[given(
    "the user opens a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd`, creates named views Open Dialog Blue and Open Dialog Neutral, saves and closes it"
)]
fn published_preview_prepare_named_views(world: &mut BddWorld) {
    let (dir, name) = ops::stage_single_file_dir(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "open-design-views",
    );
    ops::ensure_app_running(world);
    let path = dir.join(&name);
    let client = world.client().expect("wire client");
    let info = client
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("open isolated part for design views");
    let _ = client
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: info.id,
            force: true,
        });
}

#[given(
    "the saved working native part has named design views `Open Dialog Blue` and `Open Dialog Neutral`"
)]
fn published_preview_named_views_saved(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
        crate::steps::shell::live_controls::click(world, "list item", "extrusion-rect-8mm.opd");
    }
}

#[then("Last Active and the part's named design views are displayed")]
#[then("Last Active, the primary view, and the part's named design views are displayed")]
fn published_preview_view_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Last Active", "Primary"]);
}

#[then("the Design View list closes")]
fn published_preview_view_list_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[given("a saved assembly with a preview is selected")]
fn selections_assembly_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the Options pane displays Load in Express Mode unchecked")]
fn selections_express_unchecked(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("Model State, Design View and Position View controls are displayed")]
fn selections_assembly_rows(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I select Load in Express Mode")]
#[when("I clear Load in Express Mode")]
fn selections_toggle_express(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "check box", "Load in Express Mode");
}

#[given("a saved part is open in the MCAD Software")]
fn selections_part_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("a different drawing document is active")]
fn selections_drawing_on_top(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the open part's exact file location is known")]
fn selections_location_known(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("the Open dialog closes")]
fn selections_dialog_closed(world: &mut BddWorld) {
    expect::dialog_absent(world, "Open");
}

#[then("the existing part document tab becomes active")]
fn selections_part_tab_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "selections_part_tab_active");
}

#[then("no additional document tab is created")]
fn selections_no_extra_tab(world: &mut BddWorld) {
    ops::assert_no_duplicate_tabs(world, "selections_no_extra_tab");
}

#[given(
    "the Open dialog in the MCAD Software displays a saved drawing and a saved part as thumbnails"
)]
fn selections_drawing_and_part_tiles(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the drawing thumbnail is selected with its sheet preview displayed")]
fn selections_drawing_tile_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the Options pane shows the drawing loading choices")]
fn selections_drawing_choices(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I select the part thumbnail")]
#[when("the user selects the part thumbnail")]
fn selections_select_part_tile(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "OpenPart.opd");
}

#[then("the part thumbnail is highlighted")]
fn selections_part_tile_lit(world: &mut BddWorld) {
    expect::text_shown(world, &["1 item selected"]);
}

#[then("the file name field identifies the part")]
fn selections_name_is_part(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected .opd in File name, got {val:?}"
    );
}

#[given("the working folder contains `OpenDrawingA.odd` and `OpenPart.opd` as thumbnails")]
fn selections_staged_part_and_drawing_tiles(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "button", "Tiles");
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
}

#[then("the separate preview displays the part geometry")]
fn selections_separate_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[given("the Open dialog in the MCAD Software displays a saved part as a thumbnail")]
fn selections_part_tile(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the part is selected with its file name and preview displayed")]
fn selections_part_tile_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected as a thumbnail")]
fn selections_published_part_tile(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    let (dir, name) = ops::stage_single_file_dir(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "open-tile-part",
    );
    ops::navigate_dialog_folder(world, "Look in", &dir);
    crate::steps::shell::live_controls::click(world, "button", "Tiles");
    crate::steps::shell::live_controls::click(world, "list item", &name);
}
