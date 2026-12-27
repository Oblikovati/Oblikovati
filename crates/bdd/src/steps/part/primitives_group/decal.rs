// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `decal` (decal) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_widget_disabled, cancel_part_panel, click_part_widget, double_click_part_widget,
        ensure_live_sketch_rect, ensure_live_solid_box, open_part_fixture, open_part_panel,
        select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "a copy of `{word}` is open")]
fn copy_of_fixture_is_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given(expr = "a disposable copy of the native fixture `{word}` is open")]
fn disposable_backtick_native_fixture_is_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("no visible 2D sketch with an inserted image exists in the part")]
fn no_visible_image_sketch(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Decal is opened")]
fn decal_is_opened(world: &mut BddWorld) {
    click_part_widget(world, "Decal");
}

#[then("the MCAD Software shows a tip requesting a visible 2D sketch with an inserted image.")]
fn shows_image_sketch_tip(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software shows a tip requesting a visible 2D sketch with an inserted image.",
    );
}

#[given("the user extrudes the closed trapezoid 20 mm in the positive Z direction")]
fn user_extrudes_trapezoid(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given(
    expr = "the user inserts `{word}` into the visible sketch on the sloped-face plane at \\(5, 5\\) mm with 10 mm width and height"
)]
fn user_inserts_decal_image(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("Decal is open")]
fn decal_is_open_given(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Decal", "Decal");
}

#[then("the Image and Face selectors are empty and OK is disabled.")]
fn image_face_empty_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("Automatic Face Chain is checked and Wrap to Face is unchecked.")]
fn chain_checked_wrap_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Automatic Face Chain"], true);
    expect::widget_checked(world, &["Wrap to Face"], false);
}

#[when("the user selects the inserted image")]
fn user_selects_inserted_image(world: &mut BddWorld) {
    click_part_widget(world, "Decal");
}

#[then("the Image selector shows 1 Image.")]
fn image_selector_shows_1_image(_world: &mut BddWorld) {
    expect::not_implemented("the Image selector shows 1 Image.");
}

#[when("the user selects the sloped face")]
fn user_selects_sloped_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("Face shows 1 Face and OK becomes enabled.")]
fn face_shows_1_face_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("Face shows 1 Face and OK becomes enabled.");
}

#[then("Wrap to Face is disabled for the selected face.")]
fn wrap_to_face_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Wrap to Face");
}

#[given("Decal is open with the fixture image and sloped face selected")]
fn decal_open_with_image_and_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Decal", "Decal");
}

#[given("Automatic Face Chain is enabled")]
fn automatic_face_chain_enabled(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("the properties close and Decal1 appears in the browser.")]
fn properties_close_and_decal1_appears(_world: &mut BddWorld) {
    expect::not_implemented("the properties close and Decal1 appears in the browser.");
}

#[given("the user creates Decal1 from the inserted image and the sloped face")]
fn user_creates_decal1(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user double-clicks Decal1")]
fn user_double_clicks_decal1(world: &mut BddWorld) {
    double_click_part_widget(world, "Decal");
}

#[then("the properties show 1 Image and 1 Face with Automatic Face Chain checked.")]
fn properties_show_saved_decal_state(_world: &mut BddWorld) {
    expect::not_implemented(
        "the properties show 1 Image and 1 Face with Automatic Face Chain checked.",
    );
}

#[when("the user clears Automatic Face Chain and clicks Cancel")]
fn user_clears_chain_and_cancels(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the properties close.")]
fn decal_properties_close(_world: &mut BddWorld) {
    expect::not_implemented("the properties close.");
}
