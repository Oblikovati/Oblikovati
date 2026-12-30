// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `surface-trim` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{planar_faces, set_body_visible, thicken_face},
        preview_view, solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyRangeBoxArgs;

const TITLE: &str = "Surface Trim";
const FEATURE: &str = "TrimSurface1";

fn surface_center(world: &BddWorld, body: i64) -> [f64; 3] {
    let client = world.client().expect("wire client");
    let args = BodyRangeBoxArgs {
        body_index: body,
        precise: true,
        ..Default::default()
    };
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    let (min, max) = (bounds.min.expect("min"), bounds.max.expect("max"));
    [
        (min[0] + max[0]) / 2.0,
        (min[1] + max[1]) / 2.0,
        (min[2] + max[2]) / 2.0,
    ]
}

#[given("the user creates a zero-offset surface from a vertical block side face crossing XZ Plane")]
fn create_zero_offset_surface_step(world: &mut BddWorld) {
    // A side face crosses XZ when its normal is along X: the block is on both sides of XZ.
    let faces = planar_faces(world, 0).into_iter();
    let side = faces.into_iter().find(|face| face.normal[0].abs() > 0.5);
    let side = side.expect("a side face of the block that is normal to X");
    thicken_face(world, &side.key, "0 mm", "surface");
}

#[given("the user hides the original solid")]
fn hide_original_solid_step(world: &mut BddWorld) {
    set_body_visible(world, 0, false);
}

#[given("Trim Surface is open without selections")]
fn trim_surface_open_without_selections(world: &mut BddWorld) {
    panel::open(world, "Surface.Trim", TITLE);
}

#[when("the user selects XZ Plane as the cutting tool and clicks a surface region")]
fn select_xz_plane_and_click_surface_region(world: &mut BddWorld) {
    panel::press(world, "Target Surface", "button");
    solid_pick::click_space(world, surface_center(world, 1));
    expect::field_value(world, "Target Surface", "1/1");
    panel::pick_row(world, "Cutting Plane, Edge, or Curve", "XZ Plane");
    expect::field_value(world, "Cutting Plane, Edge, or Curve", "1/1");
}

#[then("the region is highlighted and OK and Apply become available")]
fn region_highlighted_and_ok_apply_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Target Surface", "1/1");
    expect::field_value(world, "Cutting Plane, Edge, or Curve", "1/1");
    expect::widget_enabled(world, &["OK", "Apply"], true);
}

#[given(
    "the user opens Trim Surface, selects XZ Plane as the cutting tool and selects a surface region for removal"
)]
fn open_trim_and_select_xz_and_region(world: &mut BddWorld) {
    trim_surface_open_without_selections(world);
    select_xz_plane_and_click_surface_region(world);
}

#[when("the user clicks the control beside Remove")]
fn click_switch_beside_remove(world: &mut BddWorld) {
    panel::choose(world, "Keep Region", "KeepOutside");
}

#[then("the highlighted region selection changes")]
fn highlighted_region_selection_changes(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, "Keep Region", "KeepOutside");
    preview_view::shown_on_a_side(world);
}

#[given(
    "the user clicks the control beside Remove twice, restoring the original highlighted region"
)]
fn click_switch_twice_restoring_original(world: &mut BddWorld) {
    panel::choose(world, "Keep Region", "KeepOutside");
    panel::choose(world, "Keep Region", "KeepInside");
}

#[then("the dialog closes and the large vertical surface is no longer visible in the canvas")]
fn dialog_closes_and_surface_trimmed(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    expect::browser_rows(world, &[FEATURE], true);
    panel::healthy(world, FEATURE);
}

#[then("Trim Surface remains open with Cutting Tool active and OK and Apply disabled")]
fn trim_remains_open_reset_after_apply(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::widget_enabled(world, &["OK", "Apply"], false);
}

#[given("the user creates Trim1 using XZ Plane and a selected removal region")]
fn create_trim1_with_xz_plane(world: &mut BddWorld) {
    open_trim_and_select_xz_and_region(world);
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

#[when("the user edits Trim1, clicks the control beside Remove, and cancels")]
fn edit_trim1_flip_and_cancel(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
    panel::choose(world, "Keep Region", "KeepOutside");
    panel::cancel(world, TITLE);
}

#[then("reopening Trim1 restores the highlighted removal region and enables OK")]
fn reopening_trim1_restores_highlight_and_ok(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
    expect::field_value(world, "Keep Region", "KeepInside");
    expect::widget_enabled(world, &["OK"], true);
}
