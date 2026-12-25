// SPDX-License-Identifier: GPL-2.0-only
//! A user gives an image slot a computed texture or a picture file.

use super::{
    form, lists, pictures,
    windows::{self, CHOOSER, TEXTURE},
    words::between,
};
use crate::{
    steps::shell::{live_controls::eventually, shared::click_control},
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const COMPUTED: [&str; 8] = [
    "Checker", "Gradient", "Marble", "Noise", "Speckle", "Tiles", "Waves", "Wood",
];
const FIXTURE: &str = "features/application/appearance-editor/fixtures/checker-blue-gold.png";
const PICTURE: &str = "checker-blue-gold.png";
const NO_IMAGE: &str = "No image selected";

/// Choose a row of the open list. A computed texture is "the texture" of the next steps.
pub(super) fn pick(world: &mut BddWorld, row: &str) {
    let is_texture = COMPUTED.contains(&row);
    lists::pick(world, row);
    if is_texture {
        world.shell.appearance.texture = Some(row.to_owned());
    }
}

/// The slot of a step: that of a named effect, or else the slot of the main section.
pub(super) fn slot(world: &mut BddWorld, text: &str) -> String {
    let effect = ["Cutouts", "Bump"]
        .into_iter()
        .find(|name| text.contains(name));
    world.shell.appearance.section = effect.map(str::to_owned);
    form::field(world, "Image").name
}

/// Give a slot this computed texture; its editor opens.
fn add(world: &mut BddWorld, text: &str, kind: &str) {
    let slot = slot(world, text);
    lists::open_image_menu(world, &slot);
    pick(world, kind);
}

#[when("I choose Checker from the Generic Image menu")]
#[when("I choose Gradient from the Generic Image menu")]
#[when("I choose Marble from the Image menu")]
#[when("I choose Noise from the Bump Image menu")]
#[when("I choose Noise from the Image menu")]
#[when("I choose Speckle from the Image menu")]
#[when("I choose Tiles from the Image menu")]
#[when("I choose Waves from the Image menu")]
#[when("I choose Wood from the Image menu")]
#[given("the user adds Gradient through the Generic Image menu and opens its Texture Editor")]
#[given("the user adds Waves through the Generic Image menu and opens its Texture Editor")]
#[given("the user adds a Checker texture through the Generic Image menu")]
fn add_texture(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let kind = COMPUTED.into_iter().find(|kind| text.contains(kind));
    add(world, text, kind.expect("a computed texture in the step"));
    windows::await_window(world, TEXTURE);
}

#[when("I choose Image from the Image slot menu")]
fn choose_picture(world: &mut BddWorld) {
    let slot = slot(world, "Image");
    lists::open_image_menu(world, &slot);
    lists::pick(world, "Image");
}

#[when("I open the Generic Image menu")]
#[when("I open the Cutouts Image menu")]
fn open_menu(world: &mut BddWorld, step: &Step) {
    let slot = slot(world, &step.value);
    lists::open_image_menu(world, &slot);
}

#[when("I close the Texture Editor and open the populated texture menu")]
fn close_and_open_menu(world: &mut BddWorld) {
    close_texture(world);
    let slot = slot(world, "Image");
    lists::open_image_menu(world, &slot);
}

#[when("I close the Texture Editor")]
fn close_texture(world: &mut BddWorld) {
    windows::close(world, TEXTURE);
    windows::await_closed(world, TEXTURE);
}

#[then("an image file chooser opens")]
#[then("a file chooser opens")]
fn chooser_opens(world: &mut BddWorld) {
    windows::await_window(world, CHOOSER);
}

#[when("I cancel the file chooser")]
fn cancel_chooser(world: &mut BddWorld) {
    windows::press(world, CHOOSER, "Cancel");
    windows::await_closed(world, CHOOSER);
}

#[given(
    "`features/application/appearance-editor/fixtures/checker-blue-gold.png` is available as the local texture image"
)]
#[given("the blue and gold checker PNG fixture is available locally")]
fn fixture_is_there(world: &mut BddWorld) {
    let path = world.pinned_fixture(FIXTURE).expect("the pinned picture");
    assert!(path.is_file(), "{}: expected a file", path.display());
}

#[when("I choose the blue and gold checker PNG fixture")]
#[when("I select the blue and gold checker PNG fixture")]
fn open_fixture(world: &mut BddWorld) {
    pictures::remember(world);
    let path = world.pinned_fixture(FIXTURE).expect("the pinned picture");
    let path = std::path::absolute(path).expect("an absolute path");
    let field = windows::control(world, CHOOSER, "text", "File name");
    crate::steps::shell::live_controls::click_node(world, &field);
    world
        .type_text(&path.to_string_lossy())
        .expect("type the path");
    click_control(world, "Open");
}

#[when("I click the image thumbnail")]
#[when("I click its Image thumbnail")]
fn open_texture(world: &mut BddWorld) {
    pictures::remember(world);
    let slot = slot(world, "Image");
    form::press(world, &slot);
    windows::await_window(world, TEXTURE);
}

#[then("the Texture Editor is not opened automatically")]
fn texture_stays_closed(world: &mut BddWorld) {
    windows::await_closed(world, TEXTURE);
}

#[then("the Texture Editor remains open")]
#[then("the separate Texture Editor opens")]
#[given("the Texture Editor is open")]
fn texture_is_open(world: &mut BddWorld) {
    windows::await_window(world, TEXTURE);
}

#[given("a generic appearance has no image selected")]
#[given("its Image slot has no image selected")]
#[given("its Image slot has no texture")]
fn main_slot_is_empty(world: &mut BddWorld) {
    let slot = slot(world, "Image");
    lists::check(world, &slot, NO_IMAGE);
}

#[then("the Image slot reports that no image is selected")]
#[then("the disabled texture slot shows no image selected")]
fn slot_is_empty_and_gray(world: &mut BddWorld) {
    lists::check(world, "Image", NO_IMAGE);
    assert!(
        !form::field(world, "Image").enabled,
        "Image: expected it gray"
    );
}

/// The slot has the texture that the user chose last, and its thumbnail has a pattern.
pub(super) fn slot_shows_texture(world: &mut BddWorld, text: &str) {
    let texture = world.shell.appearance.texture.clone();
    let texture = texture.expect("a step before this one chooses a texture");
    let slot = slot(world, text);
    lists::check(world, &slot, &texture);
    form::show(world, &slot);
    pictures::await_pattern(world, &slot);
}

#[then("the slot shows a Marble thumbnail")]
#[then("the slot shows a Noise thumbnail")]
#[then("the slot shows a speckled thumbnail")]
#[then("the Bump slot shows a noise thumbnail")]
#[then("the Cutouts slot shows a black and white checker thumbnail")]
#[then("the Generic Image slot shows the gradient thumbnail")]
#[then("the appearance shows an image in its Generic Image slot")]
#[then("the Checker texture remains in its image slot")]
#[then("the Appearance Editor remains open with the Waves texture")]
#[then("the Appearance Editor remains open with the noise thumbnail")]
#[then("the Appearance Editor remains open with the speckle texture")]
#[given("I have added a Waves texture to its Image slot")]
#[given("a Generic appearance has a Checker texture in its image slot")]
fn slot_has_texture(world: &mut BddWorld, step: &Step) {
    slot_shows_texture(world, &step.value);
}

#[then("the slot shows a Waves thumbnail and the appearance preview changes")]
#[then("the slot shows a tile thumbnail and the appearance preview changes")]
#[then("the slot shows a wood-grain thumbnail and the appearance preview changes")]
fn slot_and_preview(world: &mut BddWorld, step: &Step) {
    slot_shows_texture(world, &step.value);
    pictures::await_change(world, pictures::PREVIEW);
}

#[then("the Appearance Editor remains open with the marble thumbnail and preview")]
fn marble_stays(world: &mut BddWorld, step: &Step) {
    slot_shows_texture(world, &step.value);
    pictures::await_pattern(world, pictures::PREVIEW);
}

#[then("its Image slot shows the checker thumbnail and filename")]
#[then("the Image slot shows a blue and gold thumbnail and the image filename")]
fn slot_shows_picture(world: &mut BddWorld) {
    lists::check(world, "Image", PICTURE);
    let slot = form::show(world, "Image").name;
    super::texture_looks::await_blue_and_gold(world, &slot);
}

/// "matching" and "speckled" are the texture that the last step chose.
#[then("a separate Noise Texture Editor opens")]
#[then("a separate Texture Editor opens with a checker preview")]
#[then("a separate Texture Editor opens with a dimensioned gradient preview")]
#[then("a separate Texture Editor opens with a dimensioned tile preview")]
#[then("a separate Texture Editor opens with a marble preview")]
#[then("a separate Texture Editor opens with a matching preview")]
#[then("a separate Texture Editor opens with a noise preview")]
#[then("a separate Texture Editor opens with a speckled preview")]
fn texture_editor_opens(world: &mut BddWorld) {
    let texture = world.shell.appearance.texture.clone();
    let texture = texture.expect("a step before this one chooses a texture");
    windows::await_window(world, &format!("{TEXTURE}: {texture}"));
    pictures::await_pattern(world, pictures::SAMPLE);
    has_dimensions(world);
}

#[then("a separate Texture Editor opens with a blue and gold preview")]
#[then("a separate Texture Editor opens with the checker image preview")]
fn picture_editor_opens(world: &mut BddWorld) {
    windows::await_window(world, &format!("{TEXTURE}: {PICTURE}"));
    super::texture_looks::await_blue_and_gold(world, pictures::SAMPLE);
}

#[then("a separate Texture Editor opens with the image preview and dimensions")]
fn oak_editor_opens(world: &mut BddWorld) {
    windows::await_window(world, &format!("{TEXTURE}: Oak.png"));
    pictures::await_pattern(world, pictures::SAMPLE);
    has_dimensions(world);
}

#[then("the preview shows the sample dimensions")]
fn has_dimensions(world: &mut BddWorld) {
    eventually("size of the sample", || {
        let size = windows::control(world, TEXTURE, "label", pictures::SAMPLE);
        let is_size = size.value.contains(" mm x ") && size.value.ends_with(" mm");
        let message = || format!("sample: expected width and height, got {:?}", size.value);
        is_size.then_some(()).ok_or_else(message)
    });
}

#[when("I choose Invert Gradient")]
#[when("I enable Invert Image")]
fn invert(world: &mut BddWorld, step: &Step) {
    pictures::remember(world);
    let label = between(&step.value, "I ", "");
    let label = label
        .trim_start_matches("choose ")
        .trim_start_matches("enable ");
    form::set_switch(world, label, true);
}
