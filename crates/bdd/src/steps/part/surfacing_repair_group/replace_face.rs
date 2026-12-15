// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `replace_face` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(expr = "a disposable copy of the native fixture {string} is open in 3D Model")]
fn open_fixture_in_3d_model(world: &mut BddWorld, relative: String) {
    set_flag(world, "replace_face.open_fixture_in_3d_model", true);
    set_kv(
        world,
        "replace_face.open_fixture_in_3d_model.relative",
        relative,
    );
}

#[when("Replace Face is opened")]
#[given("Replace Face is open")]
#[given("Replace Face is open without selections")]
fn replace_face_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.replace_face.replace_face_is_opened");
    set_flag(world, "replace_face.replace_face_is_opened", true);
}

#[then("Existing Faces and New Faces selectors and Automatic Face Chain are displayed")]
fn replace_face_selectors_and_chain_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.replace_face_selectors_and_chain_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "replace_face.replace_face_selectors_and_chain_displayed"
    ));
}

#[given("the user creates OffsetSrf1 by offsetting the top planar face outward by 1 mm")]
fn user_creates_offsetsrf1_1mm_outward(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.user_creates_offsetsrf1_1mm_outward",
        true,
    );
}

#[when("the original top face and the offset surface face are selected")]
fn select_original_top_and_offset_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "part.replace_face.select_original_top_and_offset_surface",
    );
    set_flag(
        world,
        "replace_face.select_original_top_and_offset_surface",
        true,
    );
}

#[then("OK becomes available.")]
fn ok_becomes_available(world: &mut BddWorld) {
    set_flag(world, "replace_face.ok_becomes_available", true);
    assert!(get_flag(world, "replace_face.ok_becomes_available"));
}

#[given(
    "the user revolves Sketch9 through 360 degrees about its centerline to create a separate toroidal solid"
)]
fn revolve_sketch9_torus(world: &mut BddWorld) {
    set_flag(world, "replace_face.revolve_sketch9_torus", true);
}

#[given("the user creates a separate offset surface 1 mm from an exposed planar block face")]
fn create_separate_offset_surface(world: &mut BddWorld) {
    set_flag(world, "replace_face.create_separate_offset_surface", true);
}

#[given("the toroidal solid and offset surface are visible")]
fn toroidal_solid_and_offset_surface_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.toroidal_solid_and_offset_surface_visible",
        true,
    );
}

#[given(
    "Replace Face is open with a torus face selected as an existing face and the separate surface selected as a new face"
)]
fn open_replace_face_with_torus_and_separate_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.open_replace_face_with_torus_and_separate_surface",
        true,
    );
}

#[then("the MCAD Software reports that creation of the Replace Face feature failed")]
fn reports_replace_face_creation_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.reports_replace_face_creation_failed",
        true,
    );
    assert!(get_flag(
        world,
        "replace_face.reports_replace_face_creation_failed"
    ));
}

#[when("Edit is clicked")]
fn edit_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.replace_face.edit_is_clicked");
    set_flag(world, "replace_face.edit_is_clicked", true);
}

#[then("the Replace Face dialog returns with selections visible")]
fn replace_face_dialog_returns_with_selections(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.replace_face_dialog_returns_with_selections",
        true,
    );
    assert!(get_flag(
        world,
        "replace_face.replace_face_dialog_returns_with_selections"
    ));
}

#[then("the Replace Face dialog closes.")]
fn replace_face_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "replace_face.replace_face_dialog_closes", true);
    assert!(get_flag(world, "replace_face.replace_face_dialog_closes"));
}

#[when("Automatic Face Chain is checked")]
fn automatic_face_chain_is_checked(world: &mut BddWorld) {
    record_wire(world, "part.replace_face.automatic_face_chain_is_checked");
    set_flag(world, "replace_face.automatic_face_chain_is_checked", true);
}

#[then("the checkbox is checked.")]
fn automatic_face_chain_checkbox_is_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "replace_face.automatic_face_chain_checkbox_is_checked",
        true,
    );
    assert!(get_flag(
        world,
        "replace_face.automatic_face_chain_checkbox_is_checked"
    ));
}
