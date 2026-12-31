// SPDX-License-Identifier: GPL-2.0-only
//! The Image command in the live window (#4430): the file window, the place in the view, the row in
//! the browser, and the properties.

use super::{new_sketch_tool, ops};
use crate::{
    steps::{
        drawing::panel_fields,
        expect,
        shell::{
            browser_tree::tree,
            live_controls::{click, click_menu_row},
        },
        sketch::{image_view::Area, view_colors},
    },
    world::BddWorld,
};
use std::path::PathBuf;

pub(super) const CHOOSER: &str = "Open Image";
pub(super) const PROPERTIES: &str = "Image Properties";
pub(super) const FILE_TYPES: &str = "Files of type";
pub(super) const ALL_IMAGES: &str = "All Image Files (*.bmp;*.gif;*.jpg;*.jpeg;*.png)";
const FOLDER: &str = "fixtures/cad/sketch-image";
const FILE_NAME: &str = "File name";
const PROMPT: &str = "Select Sketch Point";
/// The parts of the width and the height of the view where the images have their upper left corner.
/// The windows of the command are between them.
pub(super) const UPPER_LEFT: [f64; 2] = [0.05, 0.1];
pub(super) const LOWER_RIGHT: [f64; 2] = [0.85, 0.75];

/// Press Image in the ribbon and wait for the file window.
///
/// # Example
/// `image_tool::open_chooser(world)`
pub(super) fn open_chooser(world: &mut BddWorld) {
    ops::open_folded_tool(world, "Insert", "Image");
    chooser_is_open(world, true);
}

/// The file window is on the screen, or it is not there.
///
/// # Example
/// `image_tool::chooser_is_open(world, false)`
pub(super) fn chooser_is_open(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[CHOOSER], open);
}

/// Type the path of a copy of the fixture `file` into the file window.
///
/// # Example
/// `image_tool::choose_file(world, "i.bmp")`
pub(super) fn choose_file(world: &mut BddWorld, file: &str) {
    let path = working_copy(world, file);
    panel_fields::enter_text(world, FILE_NAME, &path.to_string_lossy());
}

/// The file window has the name of `file`.
///
/// # Example
/// `image_tool::file_is_chosen(world, "checkerboard.bmp")`
pub(super) fn file_is_chosen(world: &BddWorld, file: &str) {
    let nodes = world.query_widgets().expect("query widgets");
    // The label beside the field has the same name.
    let mut fields = nodes.iter().filter(|node| node.name == FILE_NAME);
    let is_chosen = fields.any(|field| field.value.ends_with(file));
    assert!(is_chosen, "{FILE_NAME}: expected {file:?}");
}

/// The browser has the rows Image1 to `Image<count>`, and no row after them. The name of a document
/// can also have the word "Image".
///
/// # Example
/// `image_tool::rows_are(world, 1)`
pub(super) fn rows_are(world: &BddWorld, count: usize) {
    for number in 1..=count {
        expect::browser_rows(world, &[&format!("Image{number}")], true);
    }
    let next = format!("Image{}", count + 1);
    expect::browser_rows(world, &[&next], false);
}

/// Set the check box Link, which was clear.
///
/// # Example
/// `image_tool::check_link(world)`
pub(super) fn check_link(world: &mut BddWorld) {
    link_is(world, false);
    ops::click_ui(world, "Link");
    link_is(world, true);
}

/// The state of the check box Link.
///
/// # Example
/// `image_tool::link_is(world, false)`
pub(super) fn link_is(world: &BddWorld, checked: bool) {
    expect::widget_checked(world, &["Link"], checked);
}

/// Press Open; the file window closes.
///
/// # Example
/// `image_tool::accept_file(world)`
pub(super) fn accept_file(world: &mut BddWorld) {
    click(world, "button", "Open");
    chooser_is_open(world, false);
}

/// Press Cancel in the file window; the sketch is ready.
///
/// # Example
/// `image_tool::cancel_file(world)`
pub(super) fn cancel_file(world: &mut BddWorld) {
    click(world, "button", "Cancel");
    chooser_is_open(world, false);
    expect::status(world, &["Ready"]);
}

/// The command waits for the place of an image.
///
/// # Example
/// `image_tool::waits_for_place(world)`
pub(super) fn waits_for_place(world: &BddWorld) {
    expect::status(world, &[PROMPT]);
}

/// Click a place in the view, given as parts of its width and its height.
///
/// # Example
/// `image_tool::place(world, image_tool::LOWER_RIGHT)`
pub(super) fn place(world: &mut BddWorld, part: [f64; 2]) {
    waits_for_place(world);
    let at = pixel_of(world, part);
    world.click_at(at).expect("click the place of the image");
}

/// Escape ends the placement.
///
/// # Example
/// `image_tool::end_placement(world)`
pub(super) fn end_placement(world: &mut BddWorld) {
    waits_for_place(world);
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
}

/// Insert a file at a place of the view, and end the command. The image has the name `row`.
///
/// # Example
/// `image_tool::insert(world, ("i.bmp", true), image_tool::UPPER_LEFT, "Image1")`
pub(super) fn insert(
    world: &mut BddWorld,
    (file, linked): (&str, bool),
    part: [f64; 2],
    row: &str,
) {
    open_chooser(world);
    choose_file(world, file);
    if linked {
        check_link(world);
    }
    accept_file(world);
    place(world, part);
    expect::browser_rows(world, &[row], true);
    end_placement(world);
}

/// Open the properties with the menu of the browser row.
///
/// # Example
/// `image_tool::open_properties(world, "Image2")`
pub(super) fn open_properties(world: &mut BddWorld, image: &str) {
    tree::choose_in_menu(world, image, "Properties");
    expect::panel_open(world, &[PROPERTIES], true);
}

/// Change the check mark of Visibility in the menu of the browser row.
///
/// # Example
/// `image_tool::toggle_visibility(world, "Image2")`
pub(super) fn toggle_visibility(world: &mut BddWorld, image: &str) {
    tree::open_menu(world, image);
    choose_visibility(world);
}

/// Click Visibility in the menu that is open.
///
/// # Example
/// `image_tool::choose_visibility(world)`
pub(super) fn choose_visibility(world: &mut BddWorld) {
    click_menu_row(world, "Visibility");
    expect::menu_open(world, false);
}

/// Press Image while a sketch is in edit; without a sketch, a new one opens first.
///
/// # Example
/// `image_tool::open_chooser_in_new_sketch(world)`
pub(super) fn open_chooser_in_new_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    open_chooser(world);
}

/// The menu of a linked image has the row Update, and other images have none.
///
/// # Example
/// `image_tool::is_linked(world, "Image2")`
pub(super) fn is_linked(world: &mut BddWorld, image: &str) {
    tree::open_menu(world, image);
    expect::text_shown(world, &["Update"]);
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
}

/// Another program writes the bytes of `source` into the working copy `file`.
///
/// # Example
/// `image_tool::replace_file(world, "i.bmp", "i-updated.bmp")`
pub(super) fn replace_file(world: &mut BddWorld, file: &str, source: &str) {
    let [target, source] = [file, source].map(|name| working_copy(world, name));
    let copied = std::fs::copy(&source, &target);
    copied.unwrap_or_else(|cause| panic!("copy {source:?} to {target:?}: {cause}"));
}

fn working_copy(world: &mut BddWorld, file: &str) -> PathBuf {
    let copied = world.copy_pinned_fixture(&format!("{FOLDER}/{file}"));
    copied.unwrap_or_else(|cause| panic!("copy {file:?}: {cause}"))
}

/// The area of the screen around an image that has its upper left corner at `part`. A turned image
/// goes higher than its first place.
///
/// # Example
/// `image_tool::area_at(world, image_tool::LOWER_RIGHT)`
pub(super) fn area_at(world: &BddWorld, part: [f64; 2]) -> Area {
    let [left, top] = pixel_of(world, part);
    let [_, _, width, height] = view_colors::middle(world);
    let [across, down] = [width / 7, height / 5];
    [left - across / 5, top - down / 3, across, down]
}

/// The view changes when the pointer moves, because the outline is at the pointer.
///
/// # Example
/// `image_tool::outline_follows_pointer(world)`
pub(super) fn outline_follows_pointer(world: &mut BddWorld) {
    hover(world, UPPER_LEFT);
    new_sketch_tool::note_picture(world);
    hover(world, LOWER_RIGHT);
    new_sketch_tool::picture_is_same(world, false);
}

fn hover(world: &mut BddWorld, part: [f64; 2]) {
    let at = pixel_of(world, part);
    world.hover_at(at).expect("move the pointer over the view");
}

/// The pixel at these parts of the width and the height of the view.
///
/// # Example
/// `image_tool::pixel_of(world, image_tool::LOWER_RIGHT)`
pub(super) fn pixel_of(world: &BddWorld, part: [f64; 2]) -> [i16; 2] {
    let [left, top, width, height] = view_colors::middle(world);
    let along = |start: i16, size: i16, part: f64| start + (f64::from(size) * part) as i16;
    [along(left, width, part[0]), along(top, height, part[1])]
}
