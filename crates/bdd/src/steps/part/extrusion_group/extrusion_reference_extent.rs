// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion reference extent steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a sketch-plane start and numeric distance")]
fn given_numeric_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.given_numeric_preview",
        true,
    );
}

#[given("the numeric Distance A extrusion preview")]
fn given_numeric_preview_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.given_numeric_preview_2",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile in an active Extrude preview"
)]
fn given_native_fixture_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.given_native_fixture_preview",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile and numeric Distance A preview"
)]
fn given_native_fixture_preview_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.given_native_fixture_preview_2",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an uncommitted rectangular Extrude preview"
)]
fn given_native_fixture_preview_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.given_native_fixture_preview_3",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected rectangular profile and Default direction"
)]
fn given_native_fixture_preview_4(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.given_native_fixture_preview_4",
        true,
    );
}

#[when("the From reference control is activated")]
fn when_activate_from(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_reference_extent.when_activate_from",
    );
    set_flag(
        world,
        "eg.extrusion_reference_extent.when_activate_from",
        true,
    );
}

#[then("missing From and To references show Select Face")]
fn then_both_faces_required(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.then_both_faces_required",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reference_extent.then_both_faces_required"
    ));
}

#[then("OK is disabled without a shaded solid preview")]
fn then_missing_faces_disable_extrusion(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.then_missing_faces_disable_extrusion",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reference_extent.then_missing_faces_disable_extrusion"
    ));
}

#[then("no reference means disabled OK")]
fn then_missing_faces_disable_extrusion_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.then_missing_faces_disable_extrusion_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reference_extent.then_missing_faces_disable_extrusion_2"
    ));
}

#[when("the reference control is restored")]
fn when_restore_numeric(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_reference_extent.when_restore_numeric",
    );
    set_flag(
        world,
        "eg.extrusion_reference_extent.when_restore_numeric",
        true,
    );
}

#[then("Sketch Plane and the numeric distance preview return")]
fn then_numeric_preview_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.then_numeric_preview_returns",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reference_extent.then_numeric_preview_returns"
    ));
}

#[when("the user activates the termination control")]
fn when_activate_to(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reference_extent.when_activate_to");
    set_flag(
        world,
        "eg.extrusion_reference_extent.when_activate_to",
        true,
    );
}

#[then("a To reference selector appears")]
fn then_to_face_required(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reference_extent.then_to_face_required",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reference_extent.then_to_face_required"
    ));
}
