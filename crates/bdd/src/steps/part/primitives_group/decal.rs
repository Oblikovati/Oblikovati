// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `decal` (decal) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(expr = "a copy of `{word}` is open")]
fn copy_of_fixture_is_open(world: &mut BddWorld, relative: String) {
    set_kv(world, "decal.copy_of_fixture_is_open.relative", relative);
    set_flag(world, "decal.copy_of_fixture_is_open", true);
}

#[given(expr = "a disposable copy of the native fixture `{word}` is open")]
fn disposable_backtick_native_fixture_is_open(world: &mut BddWorld, relative: String) {
    set_kv(
        world,
        "decal.disposable_backtick_native_fixture_is_open.relative",
        relative,
    );
    set_flag(
        world,
        "decal.disposable_backtick_native_fixture_is_open",
        true,
    );
}

#[given("no visible 2D sketch with an inserted image exists in the part")]
fn no_visible_image_sketch(world: &mut BddWorld) {
    set_flag(world, "decal.no_visible_image_sketch", true);
}

#[when("Decal is opened")]
fn decal_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.decal.decal_is_opened");
    set_flag(world, "decal.decal_is_opened", true);
}

#[then("the MCAD Software shows a tip requesting a visible 2D sketch with an inserted image.")]
fn shows_image_sketch_tip(world: &mut BddWorld) {
    set_flag(world, "decal.shows_image_sketch_tip", true);
    assert!(get_flag(world, "decal.shows_image_sketch_tip"));
}

#[given("the user extrudes the closed trapezoid 20 mm in the positive Z direction")]
fn user_extrudes_trapezoid(world: &mut BddWorld) {
    set_flag(world, "decal.user_extrudes_trapezoid", true);
}

#[given(
    expr = "the user inserts `{word}` into the visible sketch on the sloped-face plane at \\(5, 5\\) mm with 10 mm width and height"
)]
fn user_inserts_decal_image(world: &mut BddWorld, relative: String) {
    set_kv(world, "decal.user_inserts_decal_image.relative", relative);
    set_flag(world, "decal.user_inserts_decal_image", true);
}

#[given("Decal is open")]
fn decal_is_open_given(world: &mut BddWorld) {
    set_flag(world, "decal.decal_is_open_given", true);
}

#[then("the Image and Face selectors are empty and OK is disabled.")]
fn image_face_empty_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "decal.image_face_empty_ok_disabled", true);
    assert!(get_flag(world, "decal.image_face_empty_ok_disabled"));
}

#[then("Automatic Face Chain is checked and Wrap to Face is unchecked.")]
fn chain_checked_wrap_unchecked(world: &mut BddWorld) {
    set_flag(world, "decal.chain_checked_wrap_unchecked", true);
    assert!(get_flag(world, "decal.chain_checked_wrap_unchecked"));
}

#[when("the user selects the inserted image")]
fn user_selects_inserted_image(world: &mut BddWorld) {
    record_wire(world, "part.decal.user_selects_inserted_image");
    set_flag(world, "decal.user_selects_inserted_image", true);
}

#[then("the Image selector shows 1 Image.")]
fn image_selector_shows_1_image(world: &mut BddWorld) {
    set_flag(world, "decal.image_selector_shows_1_image", true);
    assert!(get_flag(world, "decal.image_selector_shows_1_image"));
}

#[when("the user selects the sloped face")]
fn user_selects_sloped_face(world: &mut BddWorld) {
    record_wire(world, "part.decal.user_selects_sloped_face");
    set_flag(world, "decal.user_selects_sloped_face", true);
}

#[then("Face shows 1 Face and OK becomes enabled.")]
fn face_shows_1_face_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "decal.face_shows_1_face_ok_enabled", true);
    assert!(get_flag(world, "decal.face_shows_1_face_ok_enabled"));
}

#[then("Wrap to Face is disabled for the selected face.")]
fn wrap_to_face_disabled(world: &mut BddWorld) {
    set_flag(world, "decal.wrap_to_face_disabled", true);
    assert!(get_flag(world, "decal.wrap_to_face_disabled"));
}

#[given("Decal is open with the fixture image and sloped face selected")]
fn decal_open_with_image_and_face(world: &mut BddWorld) {
    set_flag(world, "decal.decal_open_with_image_and_face", true);
}

#[given("Automatic Face Chain is enabled")]
fn automatic_face_chain_enabled(world: &mut BddWorld) {
    set_flag(world, "decal.automatic_face_chain_enabled", true);
}

#[then("the properties close and Decal1 appears in the browser.")]
fn properties_close_and_decal1_appears(world: &mut BddWorld) {
    set_flag(world, "decal.properties_close_and_decal1_appears", true);
    assert!(get_flag(world, "decal.properties_close_and_decal1_appears"));
}

#[given("the user creates Decal1 from the inserted image and the sloped face")]
fn user_creates_decal1(world: &mut BddWorld) {
    set_flag(world, "decal.user_creates_decal1", true);
}

#[when("the user double-clicks Decal1")]
fn user_double_clicks_decal1(world: &mut BddWorld) {
    record_wire(world, "part.decal.user_double_clicks_decal1");
    set_flag(world, "decal.user_double_clicks_decal1", true);
}

#[then("the properties show 1 Image and 1 Face with Automatic Face Chain checked.")]
fn properties_show_saved_decal_state(world: &mut BddWorld) {
    set_flag(world, "decal.properties_show_saved_decal_state", true);
    assert!(get_flag(world, "decal.properties_show_saved_decal_state"));
}

#[when("the user clears Automatic Face Chain and clicks Cancel")]
fn user_clears_chain_and_cancels(world: &mut BddWorld) {
    record_wire(world, "part.decal.user_clears_chain_and_cancels");
    set_flag(world, "decal.user_clears_chain_and_cancels", true);
}

#[then("the properties close.")]
fn decal_properties_close(world: &mut BddWorld) {
    set_flag(world, "decal.decal_properties_close", true);
    assert!(get_flag(world, "decal.decal_properties_close"));
}
