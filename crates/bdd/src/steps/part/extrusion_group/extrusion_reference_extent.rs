// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion reference extent steps (#4305).

use super::extrude_ops::{DIRECTION, open_rectangle};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a sketch-plane start and numeric distance")]
fn given_numeric_preview(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the numeric Distance A extrusion preview")]
fn given_numeric_preview_2(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile in an active Extrude preview"
)]
fn given_native_fixture_preview(world: &mut BddWorld) {
    open_rectangle(world);
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile and numeric Distance A preview"
)]
fn given_native_fixture_preview_2(world: &mut BddWorld) {
    open_rectangle(world);
    panel::field_holds(world, "Distance", "10 mm");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an uncommitted rectangular Extrude preview"
)]
fn given_native_fixture_preview_3(world: &mut BddWorld) {
    open_rectangle(world);
    preview_view::shown(world);
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected rectangular profile and Default direction"
)]
fn given_native_fixture_preview_4(world: &mut BddWorld) {
    open_rectangle(world);
    panel::field_holds(world, DIRECTION, "Default");
}

#[when("the From reference control is activated")]
fn when_activate_from(world: &mut BddWorld) {
    panel::choose(world, "From", "Reference");
    panel::choose(world, "Extent", "To Face");
}

#[then("missing From and To references show Select Face")]
fn then_both_faces_required(world: &mut BddWorld) {
    for field in ["Start Plane", "End Face"] {
        panel::field_holds(world, field, "0/1");
        expect::text_shown(world, &[&format!("{field}: Select Face")]);
    }
}

#[then("OK is disabled without a shaded solid preview")]
fn then_missing_faces_disable_extrusion(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
    preview_view::absent(world);
}

#[then("no reference means disabled OK")]
fn then_missing_faces_disable_extrusion_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the reference control is restored")]
fn when_restore_numeric(world: &mut BddWorld) {
    panel::choose(world, "Extent", "Distance");
    panel::choose(world, "From", "Sketch Plane");
}

#[then("Sketch Plane and the numeric distance preview return")]
fn then_numeric_preview_returns(world: &mut BddWorld) {
    panel::field_holds(world, "From", "Sketch Plane");
    panel::field_holds(world, "Distance", "10 mm");
    preview_view::shown(world);
}

#[when("the user activates the termination control")]
fn when_activate_to(world: &mut BddWorld) {
    panel::choose(world, "Extent", "To Face");
}

#[then("a To reference selector appears")]
fn then_to_face_required(world: &mut BddWorld) {
    panel::field_holds(world, "End Face", "0/1");
}
