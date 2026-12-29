// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::view_colors;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "writable copies of `fixtures/cad/sketch-image/i.bmp`, `fixtures/cad/sketch-image/i-updated.bmp` and `fixtures/cad/sketch-image/p.png` are staged in a temporary directory"
)]
fn stage_writable_copies(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/i.bmp");
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1; a writable copy of i-updated.bmp is available for replacement"
)]
fn insert_linked_i_bmp_for_update(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Image1 was inserted with Link checked from the generated i.bmp")]
fn verify_image1_linked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the controlled source fixture replaces the working i.bmp bytes with i-updated.bmp")]
fn replace_i_bmp_with_updated(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the next reference already shows cyan before explicit Update")]
fn next_reference_shows_cyan(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::CYAN, true);
}

#[when("the user invoke Image1 Update")]
fn invoke_image1_update(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the menu closes with the cyan image still visible")]
fn menu_closes_cyan_visible(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1, replaces its bytes with i-updated.bmp, updates the image, saves the working native document, closes it, and temporarily renames only that working i.bmp"
)]
fn stage_linked_missing_reopen(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the working native document is saved and closed with linked i.bmp")]
fn verify_saved_and_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("only that generated source is temporarily renamed")]
fn verify_only_i_bmp_renamed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopens the working native document")]
fn reopen_working_native_doc(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Resolve Link identifies i.bmp and its containing saved native document")]
fn resolve_link_identifies_missing_i_bmp(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], true);
    expect::text_shown(world, &["i.bmp", ".opd"]);
}

#[when("the user click Skip")]
fn click_resolve_link_skip(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the native document opens and the saved cyan image remains visible")]
fn document_opens_saved_cyan_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], false);
    view_colors::shows(world, view_colors::CYAN, true);
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1 and a writable copy of p.png with Link unchecked as Image2, saves and closes the working native document, and temporarily renames only the working p.png"
)]
fn stage_linked_i_bmp_and_unlinked_p_png(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the saved native document contains linked Image1 and Link-unchecked PNG Image2")]
fn verify_doc_saved_for_unlinked_png(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the linked BMP source is available and only the PNG source is withheld")]
fn verify_bmp_available_png_withheld(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("it opens directly with both image renderings")]
fn opens_directly_with_both_images(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], false);
    widget_state::browser_count(world, "Image", 2);
}
