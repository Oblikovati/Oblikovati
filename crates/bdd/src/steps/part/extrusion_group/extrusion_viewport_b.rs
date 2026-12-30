// SPDX-License-Identifier: GPL-2.0-only
//! Change an extrusion that the part has already, and a work plane for a projection (#4305, #4432).

use super::extrude_ops::{BLOCK_CM3, FIRST, accept, one_solid, preview_changed, reopen};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{create_work_plane, work_plane_count},
            preview_view,
            shared::{cancel_part_panel, ensure_live_part},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const DISTANCE: &str = "Distance";

#[given("the MCAD Software is displaying a part in the solid modeling workspace")]
fn given_open_part(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the fixture contains its accepted 8 mm extrusion")]
fn given_published_edit_fixture(world: &mut BddWorld) {
    expect::browser_rows(world, &[FIRST], true);
    one_solid(world, BLOCK_CM3);
}

#[when("the user opens that extrusion for modification")]
#[given("the user opens the fixture extrusion for modification")]
fn when_open_editor(world: &mut BddWorld) {
    reopen(world, FIRST);
}

#[then("its current selection and parameters are displayed")]
fn then_restored_parameters(world: &mut BddWorld) {
    panel::field_holds(world, "Profiles", "1");
    panel::field_holds(world, DISTANCE, "8 mm");
}

#[when("the user changes its extrusion distance from 8 mm to 6 mm")]
fn when_change_distance(world: &mut BddWorld) {
    panel::field_holds(world, DISTANCE, "8 mm");
    world.part.last_preview = Some(preview_view::now(world).numbers());
    panel::enter(world, DISTANCE, "6 mm");
}

#[then("the preview reflects the pending modification")]
fn then_changed_preview(world: &mut BddWorld) {
    preview_changed(world);
    // The solid of the part stays as it is until the user accepts.
    one_solid(world, BLOCK_CM3);
}

#[given("the user changes its distance from 8 mm to 6 mm and the changed preview is visible")]
fn given_changed_distance(world: &mut BddWorld) {
    when_change_distance(world);
    then_changed_preview(world);
}

#[when("the user confirms the modification")]
fn when_accept_edit(world: &mut BddWorld) {
    accept(world, FIRST);
}

#[then("the existing extrusion remains in the model browser")]
fn then_updated_feature(world: &mut BddWorld) {
    expect::browser_rows(world, &[FIRST], true);
    expect::browser_rows(world, &["Extrusion2"], false);
}

#[then("the updated result appears in the viewport")]
fn then_updated_result(world: &mut BddWorld) {
    one_solid(world, BLOCK_CM3 * 6.0 / 8.0);
    expect::solid_visible(world);
}

#[when("the user cancels the modification")]
fn when_cancel_edit(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the edit panel closes")]
fn then_edit_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the previously committed model remains visible")]
fn then_original_result(world: &mut BddWorld) {
    one_solid(world, BLOCK_CM3);
    expect::solid_visible(world);
}

#[when("the user chooses Offset from Plane based on XZ Plane")]
fn when_choose_xz_plane_for_offset(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::select_refs(world, &["origin/plane/xz"]);
}

#[when("the user sets its offset to 50 mm and accepts")]
fn when_accept_fifty_millimetre_offset(world: &mut BddWorld) {
    create_work_plane(
        world,
        &oblikovati_api::types::WORK_PLANE_OFFSET.0,
        &["origin/plane/xz"],
        "50 mm",
    );
}

#[then("Work Plane1 is available for a sketch outside the source solid")]
fn then_inspect_projection_offset(world: &mut BddWorld) {
    assert_eq!(work_plane_count(world), 1, "work planes of the part");
    expect::browser_rows(world, &["Work Plane1"], true);
}
