// SPDX-License-Identifier: GPL-2.0-only
//! A section shows the fields that the step names.

use super::{
    form, lists,
    windows::{self, TEXTURE},
    words::names,
};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, then};

const PLACE: [&str; 6] = [
    "X Offset",
    "Y Offset",
    "Z Offset",
    "X Rotation",
    "Y Rotation",
    "Z Rotation",
];
const LINK: &str = "Link texture transforms";
const FLAT: [&str; 6] = [
    "X Offset",
    "Y Offset",
    "Sample Width",
    "Sample Height",
    "Horizontal Repeat",
    "Vertical Repeat",
];

pub(super) fn shown(world: &BddWorld, fields: &[&str]) {
    for label in fields {
        form::field(world, label);
    }
}

#[then("the Generic section shows Color, Image, Image Fade, Glossiness and Highlights")]
#[then("Amount, Image, Image Fade, Translucency and Refraction are shown")]
#[then("the Ceramic section shows Type, Color and Finish")]
#[then("its Concrete section shows Color and Sealant")]
#[then("the Glazing section shows Color, Reflectance and Sheets of Glass")]
#[then("the Masonry section shows Type, Color and Finish")]
#[then("the Plastic section shows Type, Color and Finish")]
#[then("its main section shows Color and Highlight Spread")]
#[then("Solid Glass shows Color, Reflectance, Refraction and Roughness")]
#[then("Wall Paint shows Color, Finish and Application")]
#[then("Noise Threshold shows Low, High, Levels and Phase")]
#[then("Noise shows Type, Amount, Size, Phase and Levels")]
#[then("it shows Color and Size")]
#[then("it shows Type and Amount")]
#[then("Pearl also shows Color and Blend")]
#[then("its Appearance section shows Color 1, Color 2 and Distribution")]
#[then("its Appearance section shows Color 1, Color 2 and Size")]
#[then(
    "its Appearance section shows Color 1, Color 2, Radial Noise, Axial Noise and Grain Thickness"
)]
#[then("its Appearance section shows Noise Type, Size, Color 1 and Color 2")]
#[then("its Appearance section shows Stone Color, Vein Color, Vein Spacing and Vein Width")]
#[then("the Texture Editor shows Color 1, Color 2 and Soften")]
fn section_shows(world: &mut BddWorld, step: &Step) {
    let text = step.value.trim_end_matches(" are shown");
    let fields = text
        .split_once(" shows ")
        .map_or(text, |(_, fields)| fields);
    shown(world, &names(fields));
}

#[then("the Mirror section shows a Color control")]
fn mirror_shows(world: &mut BddWorld) {
    shown(world, &["Color"]);
}

#[then(
    "it shows numeric controls for Number, Radius, Len Min, Len Max, Amplitude, Phase and Random Seed"
)]
fn numbers_shown(world: &mut BddWorld, step: &Step) {
    let (_, fields) = step.value.split_once(" for ").expect("\"for\" and fields");
    for label in names(fields) {
        let node = form::field(world, label);
        assert_eq!(node.role, "text", "{label}: expected a number field");
    }
}

#[then("Glossiness and Angle Falloff controls appear alongside Finish")]
fn custom_coat_shows(world: &mut BddWorld) {
    shown(world, &["Glossiness", "Angle Falloff", "Finish"]);
}

#[then("a Stain Color control appears beneath Stain")]
fn stain_color_shows(world: &mut BddWorld) {
    let above = form::show(world, "Stain").center();
    let below = form::show(world, "Stain Color").center();
    let row = |place: Option<[i16; 2]>| place.expect("a field on the screen")[1];
    assert!(row(above) < row(below), "expected Stain Color below Stain");
}

#[then("Stone shows an Image thumbnail and filename and a Finish control")]
fn stone_shows(world: &mut BddWorld) {
    lists::check(world, "Image", "Granite.png");
    shown(world, &["Finish"]);
}

#[then("Wood shows an Image thumbnail and filename, Stain, Finish and Used For")]
fn wood_shows(world: &mut BddWorld) {
    lists::check(world, "Image", "Oak.png");
    shown(world, &["Stain", "Finish", "Used For"]);
}

#[then("it shows an image thumbnail, image filename and Amount control")]
fn relief_shows(world: &mut BddWorld) {
    lists::check(world, "Image", "Masonry.png");
    super::pictures::await_pattern(world, "Relief Pattern Image");
    shown(world, &["Amount"]);
}

#[then("Pattern shows Type and tile counts per row and per column")]
fn pattern_shows(world: &mut BddWorld) {
    shown(
        world,
        &["Type", "Tile Count Per Row", "Tile Count Per Column"],
    );
}

#[then(
    "Tile Appearance, Grout Appearance, Stacking Layout, Row Modify, Column Modify and Transforms sections are present"
)]
#[then("it has Noise, Noise Threshold and Transforms sections")]
fn sections_present(world: &mut BddWorld, step: &Step) {
    let text = step.value.trim_start_matches("it has ");
    let titles = text.split(" sections").next().unwrap_or(text);
    for title in names(titles) {
        form::header(world, title);
    }
}

#[then("Position shows X, Y and Z offsets and three XYZ Rotation values")]
fn solid_place(world: &mut BddWorld) {
    shown(world, &PLACE);
}

#[then(
    "Transforms offers Link texture transforms and three-dimensional position and rotation controls"
)]
#[then(
    "its Transforms section offers Link texture transforms and three-dimensional position and rotation controls"
)]
#[then(
    "its Transforms section offers linked texture transforms and three-dimensional position and rotation controls"
)]
fn solid_transforms(world: &mut BddWorld) {
    form::header(world, "Transforms");
    shown(world, &[LINK]);
    shown(world, &PLACE);
}

#[then("its Transforms section offers Link texture transforms")]
fn linked_transforms(world: &mut BddWorld) {
    shown(world, &[LINK]);
}

#[then("its Transforms section shows Position, Scale and Repeat controls")]
#[then("its transforms include position, scale and horizontal and vertical repeat controls")]
#[then("its transforms show position, scale and horizontal and vertical repeat controls")]
fn flat_transforms(world: &mut BddWorld) {
    form::header(world, "Transforms");
    shown(world, &FLAT);
}

/// The source is the file whose name the title of the window has.
fn source_shown(world: &BddWorld) {
    let title = windows::await_window(world, TEXTURE).name;
    let (_, name) = title.split_once(": ").expect("a texture name in the title");
    windows::control(world, TEXTURE, "label", &format!("Source: {name}"));
    assert!(
        name.ends_with(".png"),
        "source {name:?}: expected a picture file"
    );
}

#[then("its Image section shows the source filename, Brightness and Invert Image")]
#[then("the Texture Editor shows Source, Brightness and Invert Image")]
fn picture_section(world: &mut BddWorld) {
    source_shown(world);
    shown(world, &["Brightness", "Invert Image"]);
}

#[then("it shows Source, Brightness, Invert Image, position, scale and repeat controls")]
fn picture_form(world: &mut BddWorld) {
    picture_section(world);
    flat_transforms(world);
}

#[then(
    "the Texture Editor shows Gradient Type, a gradient ramp, Color, Interpolation, Position and Invert Gradient"
)]
fn gradient_form(world: &mut BddWorld) {
    shown(
        world,
        &["Gradient Type", "Color", "Interpolation", "Position"],
    );
    shown(world, &["Invert Gradient"]);
    let ramp = form::field(world, "Gradient Ramp");
    assert!(
        ramp.center().is_some(),
        "gradient ramp: expected it on the screen"
    );
}
