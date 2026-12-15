// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open and `fixtures/cad/blank-drawing.odd` is the active drawing"
)]
fn published_entry_published_open_part_and_drawing(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.published_open_part_and_drawing.161",
    );
}

#[when("I press Control+O and choose the already open part at that location")]
#[when("the user presses Control+O and chooses the already open part at that location")]
fn published_entry_choose_open_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_entry.choose_open_part.162",
    );
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open and active in the MCAD Software")]
fn published_preview_part_one_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_preview.part_one_active.163",
    );
}

#[given("a folder contains a saved part with a preview and metadata")]
fn published_preview_saved_preview_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_preview.saved_preview_part.164",
    );
}

#[given(
    "the folder contains `fixtures/cad/extrusion/extrusion-rect-8mm.opd` with a saved preview and metadata"
)]
fn published_preview_published_preview_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_preview.published_preview_part.165",
    );
}

#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with its name and preview")]
#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected in the detailed file list")]
#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected in Details view")]
#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with saved document properties and a thumbnail"
)]
fn published_preview_preview_target_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_preview.preview_target_selected.166",
    );
}

#[given(
    "the user opens a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd`, creates named views Open Dialog Blue and Open Dialog Neutral, saves and closes it"
)]
fn published_preview_prepare_named_views(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_preview.prepare_named_views.167",
    );
}

#[given(
    "the saved working native part has named design views `Open Dialog Blue` and `Open Dialog Neutral`"
)]
fn published_preview_named_views_saved(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "published_preview.named_views_saved.168",
    );
}

#[then("Last Active and the part's named design views are displayed")]
#[then("Last Active, the primary view, and the part's named design views are displayed")]
fn published_preview_view_rows(world: &mut BddWorld) {
    step_check(world, "document_opening", "published_preview.view_rows.169");
}

#[then("the Design View list closes")]
fn published_preview_view_list_closed(world: &mut BddWorld) {
    step_check(
        world,
        "document_opening",
        "published_preview.view_list_closed.170",
    );
}

#[given("a saved assembly with a preview is selected")]
fn selections_assembly_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.assembly_selected.171",
    );
}

#[given("the Options pane displays Load in Express Mode unchecked")]
fn selections_express_unchecked(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.express_unchecked.172",
    );
}

#[given("Model State, Design View and Position View controls are displayed")]
fn selections_assembly_rows(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.assembly_rows.173");
}

#[when("I select Load in Express Mode")]
#[when("the user selects Load in Express Mode")]
#[when("I clear Load in Express Mode")]
#[when("the user clears Load in Express Mode")]
fn selections_toggle_express(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.toggle_express.174");
}

#[then("Design View and Position View become unavailable")]
fn selections_views_off(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.views_off.175");
}

#[then("Model State remains available")]
fn selections_state_on(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.state_on.176");
}

#[then("Design View and Position View become available again")]
fn selections_views_on(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.views_on.177");
}

#[then("the assembly preview remains displayed")]
fn selections_assembly_preview(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.assembly_preview.178");
}

#[given("a saved part is open in the MCAD Software")]
fn selections_part_open(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.part_open.179");
}

#[given("a different drawing document is active")]
fn selections_drawing_on_top(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.drawing_on_top.180");
}

#[given("the open part's exact file location is known")]
fn selections_location_known(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.location_known.181");
}

#[when("the user chooses Open")]
fn selections_press_open(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.press_open.182");
}

#[then("the Open dialog closes")]
fn selections_dialog_closed(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.dialog_closed.183");
}

#[then("the existing part document tab becomes active")]
fn selections_part_tab_active(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.part_tab_active.184");
}

#[then("no additional document tab is created")]
fn selections_no_extra_tab(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.no_extra_tab.185");
}

#[then("the drawing tab remains available")]
fn selections_drawing_tab_kept(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.drawing_tab_kept.186");
}

#[given(
    "the Open dialog in the MCAD Software displays a saved drawing and a saved part as thumbnails"
)]
fn selections_drawing_and_part_tiles(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.drawing_and_part_tiles.187",
    );
}

#[given("the drawing thumbnail is selected with its sheet preview displayed")]
fn selections_drawing_tile_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.drawing_tile_selected.188",
    );
}

#[given("the Options pane shows the drawing loading choices")]
fn selections_drawing_choices(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.drawing_choices.189");
}

#[when("I select the part thumbnail")]
#[when("the user selects the part thumbnail")]
fn selections_select_part_tile(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.select_part_tile.190");
}

#[then("the part thumbnail is highlighted")]
fn selections_part_tile_lit(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.part_tile_lit.191");
}

#[then("the file name field identifies the part")]
fn selections_name_is_part(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.name_is_part.192");
}

#[given("the working folder contains `OpenDrawingA.odd` and `OpenPart.opd` as thumbnails")]
fn selections_staged_part_and_drawing_tiles(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.staged_part_and_drawing_tiles.193",
    );
}

#[then("the separate preview displays the part geometry")]
fn selections_separate_preview(world: &mut BddWorld) {
    step_check(world, "document_opening", "selections.separate_preview.194");
}

#[given("the Open dialog in the MCAD Software displays a saved part as a thumbnail")]
fn selections_part_tile(world: &mut BddWorld) {
    step_op(world, "document_opening", "selections.part_tile.195");
}

#[given("the part is selected with its file name and preview displayed")]
fn selections_part_tile_selected(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.part_tile_selected.196",
    );
}

#[given("`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected as a thumbnail")]
fn selections_published_part_tile(world: &mut BddWorld) {
    step_op(
        world,
        "document_opening",
        "selections.published_part_tile.197",
    );
}
