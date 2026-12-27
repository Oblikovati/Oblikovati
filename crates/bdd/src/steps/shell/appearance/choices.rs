// SPDX-License-Identifier: GPL-2.0-only
//! A user opens a list, reads its rows, and chooses one of them.

use super::{
    form, lists,
    windows::KINDS,
    words::{between, names},
};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, then, when};

/// Rows whose names have "and" or a comma are not in the application, thus the text splits safely.
#[then("it offers Based on Wood Grain and Custom")]
#[then(
    "it offers Candle, Incandescent Bulb, Floodlight, Moonlight, Daylight Warm, Daylight Cool, Xenon Arc Lamp, TV Screen and Custom"
)]
#[then("it offers Car Paint, Chrome, Matte and Custom")]
#[then("it offers Clear, Green, Gray, Blue, Blue Green, Bronze and Custom")]
#[then(
    "it offers Dim Glow, LED Panel, LED Screen, Cell Phone Screen, CRT Television, Lamp Shade Exterior, Lamp Shade Interior, Desk Lamp Lens, Halogen Lamp Lens, Frosted Bulb and Custom"
)]
#[then("it offers Flat/Matte, Eggshell, Platinum, Pearl, Semi-gloss and Gloss")]
#[then("it offers Flooring and Furniture")]
#[then("it offers Glossy Varnish, Semi-gloss Varnish, Satin Varnish and Unfinished")]
#[then("it offers Glossy, Matte and Unfinished")]
#[then(
    "it offers Linear asymmetrical, Box, Diagonal, Light normal, Linear, Camera normal, Pong, Radial, Spiral, Sweep and Tartan"
)]
#[then("it offers Non-Metallic and Metallic")]
#[then("it offers None and Tile")]
#[then("it offers Plastic (Solid), Plastic (Transparent) and Vinyl")]
#[then("it offers Polished, Glossy and Matte")]
#[then("it offers Polished, Glossy, Matte and Unfinished")]
#[then("it offers Roller, Brush and Spray")]
#[then(
    "it offers Running Bond, Common Flemish Bond, English Bond, 1/2 Running Bond, Stack Bond, Fine Running Bond, Fine Stack Bond and Custom"
)]
#[then("it offers Smooth and Orange Peel")]
#[then(
    "it offers Swimming Pool, Generic Reflecting Pool, Generic Stream/River, Generic Pond/Lake and Generic Sea/Ocean"
)]
#[then(
    "it offers Tropical, Algae/Green, Murky/Brown, Generic Reflecting Pool, Generic Stream/River, Generic Pond/Lake, Generic Sea/Ocean and Custom"
)]
#[then("it offers Image, Checker, Gradient, Marble, Noise, Speckle, Tiles, Waves and Wood")]
#[then("it offers Polished, Semi-polished, Satin and Brushed")]
#[then("it offers Automatic and Custom Image")]
#[then("it offers Broom Straight, Broom Curved, Smooth, Polished and Stamped/Custom")]
#[then(
    "it offers Aluminum, Anodized Aluminum, Chrome, Copper, Brass, Bronze, Stainless Steel and Zinc"
)]
#[then("it offers Grid Light, Plaza, Snowfield and Warm Light")]
#[then("the list offers Air, Water, Alcohol, Quartz, Glass, Diamond and Custom")]
fn open_list_offers(world: &mut BddWorld, step: &Step) {
    lists::offers(world, &names(between(&step.value, "offers ", "")));
}

#[then("Type offers Ceramic and Porcelain")]
#[then("Finish offers High Gloss / Glazed, Satin and Matte")]
#[then("Type offers Wavy and Custom")]
#[then("Sealant offers None, Epoxy and Acrylic")]
#[then("Distribution offers 2D and 3D")]
#[then("Noise Type offers Regular, Fractal and Turbulence")]
#[then("its Type list offers CMU and Masonry")]
#[then("its Type list offers Chromatic and Second Color")]
fn field_offers(world: &mut BddWorld, step: &Step) {
    let (label, rows) = step
        .value
        .split_once(" offers ")
        .expect("\"field offers rows\"");
    let label = label.trim_start_matches("its ").trim_end_matches(" list");
    lists::open(world, label);
    lists::offers(world, &names(rows));
}

#[when("I open Application")]
#[when("I open Color")]
#[when("I open Finish")]
#[when("I open Gradient Type")]
#[when("I open Horizontal Repeat")]
#[when("I open Pattern Type")]
#[when("I open Type")]
#[when("I open Used For")]
#[when("I open the Color Temperature list")]
#[when("I open the Color list")]
#[when("I open the Glazing Color list")]
#[when("I open the Highlights list")]
#[when("I open the Luminance list")]
#[when("I open the Plastic Type list")]
#[when("I open the relief Type list")]
#[when("I open the Metal Type list")]
#[when("I open the Finish list")]
#[when("I open the Refraction preset list")]
fn open_list(world: &mut BddWorld, step: &Step) {
    let label = between(&step.value, "I open ", "");
    let label = label.trim_start_matches("the ");
    let label = label.trim_end_matches(" list").trim_end_matches(" preset");
    lists::open(world, caption(label));
}

/// "Glazing Color" and "relief Type" have the kind or the section before the caption.
fn caption(label: &str) -> &str {
    let prefixes = KINDS.into_iter().chain(["Pattern", "relief"]);
    let mut rest = prefixes.filter_map(|prefix| label.strip_prefix(prefix)?.strip_prefix(' '));
    rest.next().unwrap_or(label)
}

#[when("I expand Top Coat and open its Type list")]
#[when("I expand Finish Bumps and open its Type list")]
#[when("I expand Weathering and open its Type list")]
fn expand_and_open(world: &mut BddWorld, step: &Step) {
    form::expand(world, between(&step.value, "expand ", " and open"));
    lists::open(world, "Type");
}

/// The rows are in the list that the last step opened.
#[when("I choose Checker")]
#[when("I choose Custom")]
#[when("I choose None")]
#[when("I select Blue")]
#[when("I select Brush")]
#[when("I select Candle")]
#[when("I select Custom")]
#[when("I select Furniture")]
#[when("I select Generic Sea/Ocean")]
#[when("I select LED Panel")]
#[when("I select Matte")]
#[when("I select Metallic")]
#[when("I select Plastic (Transparent)")]
#[when("I select Radial")]
#[when("I select Running Bond")]
#[when("I select Second Color")]
#[when("I select Brass")]
fn pick_row(world: &mut BddWorld, step: &Step) {
    let row = step.value.trim_start_matches("I select ");
    super::textures::pick(world, row.trim_start_matches("I choose "));
}

#[when("I select CMU as Type")]
#[when("I select Ceramic as its Type")]
#[when("I select Matte as its Finish")]
#[when("I select Epoxy as Sealant")]
#[when("I select Fractal as Noise Type")]
fn choose_as(world: &mut BddWorld, step: &Step) {
    let (row, label) = between(&step.value, "select ", "")
        .split_once(" as ")
        .expect("\"row as field\"");
    lists::choose(world, label.trim_start_matches("its "), row);
}

#[when("I choose Custom for the bump type")]
fn choose_custom_bump(world: &mut BddWorld) {
    lists::open(world, "Type");
    lists::pick(world, "Custom");
}

#[when("I select 2D distribution")]
fn choose_flat_waves(world: &mut BddWorld) {
    world.shell.appearance.section = None;
    lists::choose(world, "Distribution", "2D");
}

#[when("I change Plastic Type from Plastic (Solid) to Vinyl")]
fn choose_vinyl(world: &mut BddWorld) {
    lists::check(world, "Type", "Plastic (Solid)");
    lists::choose(world, "Type", "Vinyl");
}

#[when("I change Finish to Matte without applying")]
fn choose_matte(world: &mut BddWorld) {
    world.shell.appearance.edited = Some(super::windows::edited_name(world));
    lists::choose(world, "Finish", "Matte");
}

#[when("I select Fractal and expand Noise Threshold")]
fn choose_fractal(world: &mut BddWorld) {
    lists::pick(world, "Fractal");
    form::expand(world, "Noise Threshold");
}
