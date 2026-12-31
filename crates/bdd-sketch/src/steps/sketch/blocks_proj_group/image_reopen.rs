// SPDX-License-Identifier: GPL-2.0-only
//! Steps for `image` that save the document, close it, and open its file again (#4430).

use super::image_tool::{self, LOWER_RIGHT, UPPER_LEFT};
use super::ops;
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::{image_view, shared, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::path::PathBuf;

const SKETCH: &str = "Sketch2";

/// The working copy of a picture is beside the document.
fn picture_path(world: &BddWorld, file: &str) -> PathBuf {
    let document = world.shell.active_document_path.clone();
    document
        .expect("the file of the document")
        .with_file_name(file)
}

fn withhold(world: &BddWorld, file: &str) {
    let path = picture_path(world, file);
    let away = path.with_extension("away");
    let moved = std::fs::rename(&path, &away);
    moved.unwrap_or_else(|cause| panic!("rename {path:?} to {away:?}: {cause}"));
}

/// The files of the document that are in their place, or not.
fn pictures_are(world: &BddWorld, wanted: [(&str, bool); 2]) {
    let found = wanted.map(|(file, _)| (file, picture_path(world, file).exists()));
    assert_eq!(found, wanted, "pictures beside the document");
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1, replaces its bytes with i-updated.bmp, updates the image, saves the working native document, closes it, and temporarily renames only that working i.bmp"
)]
fn close_with_linked_image_and_withhold(world: &mut BddWorld) {
    image_tool::insert(world, ("i.bmp", true), LOWER_RIGHT, "Image1");
    image_tool::replace_file(world, "i.bmp", "i-updated.bmp");
    tree::choose_in_menu(world, "Image1", "Update");
    shared::finish_and_save(world);
    shared::close_document(world);
    withhold(world, "i.bmp");
}

#[given("the working native document is saved and closed with linked i.bmp")]
#[given("the saved native document contains linked Image1 and Link-unchecked PNG Image2")]
fn document_is_saved_and_closed(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.documents().list().expect("documents.list");
    let open = listed.documents.unwrap_or_default();
    assert!(open.is_empty(), "documents: expected none, got {open:?}");
}

#[given("only that generated source is temporarily renamed")]
fn only_i_bmp_is_away(world: &mut BddWorld) {
    pictures_are(world, [("i.bmp", false), ("p.png", true)]);
}

#[when("the user reopens the working native document")]
fn reopen_working_document(world: &mut BddWorld) {
    shared::open_closed_document(world);
}

#[then("Resolve Link identifies i.bmp and its containing saved native document")]
fn resolve_link_identifies_missing_i_bmp(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], true);
    let document = world.shell.active_document_path.clone();
    let document = document.expect("the file of the document");
    let name = document.file_name().expect("the name of the file");
    expect::text_shown(world, &["i.bmp", &name.to_string_lossy()]);
}

#[when("the user click Skip")]
fn click_resolve_link_skip(world: &mut BddWorld) {
    click(world, "button", "Skip");
}

#[then("the native document opens and the saved cyan image remains visible")]
fn document_opens_saved_cyan_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], false);
    view_colors::shows(world, image_view::CYAN, true);
}

#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1 and a writable copy of p.png with Link unchecked as Image2, saves and closes the working native document, and temporarily renames only the working p.png"
)]
fn close_with_two_images_and_withhold(world: &mut BddWorld) {
    image_tool::insert(world, ("i.bmp", true), UPPER_LEFT, "Image1");
    image_tool::insert(world, ("p.png", false), LOWER_RIGHT, "Image2");
    shared::finish_and_save(world);
    shared::close_document(world);
    withhold(world, "p.png");
}

#[given("the linked BMP source is available and only the PNG source is withheld")]
fn only_p_png_is_away(world: &mut BddWorld) {
    pictures_are(world, [("i.bmp", true), ("p.png", false)]);
}

#[then("it opens directly with both image renderings")]
fn opens_directly_with_both_images(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], false);
    image_view::are_shown(world, 2);
}

#[when("the user edit Sketch2")]
fn edit_sketch2(world: &mut BddWorld) {
    let index = shared::sketch_index_named(world, SKETCH);
    ops::edit_and_sync(world, index);
}

#[when("the user close Properties and save and reopen the document")]
fn close_properties_save_and_reopen(world: &mut BddWorld) {
    click(world, "button", "OK");
    expect::panel_open(world, &[image_tool::PROPERTIES], false);
    shared::finish_and_save(world);
    shared::close_and_reopen(world, SKETCH);
}
