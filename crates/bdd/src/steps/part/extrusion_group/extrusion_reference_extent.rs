// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion reference extent steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_widget_disabled, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        open_part_fixture, open_part_panel,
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
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile in an active Extrude preview"
)]
fn given_native_fixture_preview(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile and numeric Distance A preview"
)]
fn given_native_fixture_preview_2(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an uncommitted rectangular Extrude preview"
)]
fn given_native_fixture_preview_3(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected rectangular profile and Default direction"
)]
fn given_native_fixture_preview_4(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("the From reference control is activated")]
fn when_activate_from(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("missing From and To references show Select Face")]
fn then_both_faces_required(_world: &mut BddWorld) {
    expect::not_implemented("missing From and To references show Select Face");
}

#[then("OK is disabled without a shaded solid preview")]
fn then_missing_faces_disable_extrusion(_world: &mut BddWorld) {
    expect::not_implemented("OK is disabled without a shaded solid preview");
}

#[then("no reference means disabled OK")]
fn then_missing_faces_disable_extrusion_2(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the reference control is restored")]
fn when_restore_numeric(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Sketch Plane and the numeric distance preview return")]
fn then_numeric_preview_returns(_world: &mut BddWorld) {
    expect::not_implemented("Sketch Plane and the numeric distance preview return");
}

#[when("the user activates the termination control")]
fn when_activate_to(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("a To reference selector appears")]
fn then_to_face_required(_world: &mut BddWorld) {
    expect::not_implemented("a To reference selector appears");
}
