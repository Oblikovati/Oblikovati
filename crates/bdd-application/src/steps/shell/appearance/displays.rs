// SPDX-License-Identifier: GPL-2.0-only
//! A field shows the value that the step tells.

use super::{
    form, lists, numbers,
    windows::{self, EDITOR},
    words::number,
};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then};

/// "Glossiness displays 17" and "Used For shows Furniture".
fn check_claim(world: &mut BddWorld, claim: &str) {
    let parts = claim.split_once(" displays ");
    let parts = parts.or_else(|| claim.split_once(" shows "));
    let (label, value) =
        parts.unwrap_or_else(|| panic!("{claim:?}: expected \"field shows value\""));
    let label = label
        .trim_start_matches("the ")
        .trim_end_matches(" control");
    let label = label.trim_start_matches("relief ");
    if let Some((name, amount)) = value.split_once(" with value ") {
        lists::check(world, label, name);
        return numbers::check(world, &format!("{label} Value"), amount);
    }
    match number(value) {
        Some(_) => numbers::check(world, label, value),
        None => lists::check(world, label, value),
    }
}

#[then("Amount displays 0.05")]
#[then("Color Temperature displays Candle with value 1850.00")]
#[then("Color Temperature displays Custom with value 6500.00")]
#[then("Luminance displays Dim Glow with value 10.00")]
#[then("Luminance displays LED Panel with value 100.00")]
#[then("Glossiness displays 17 and Highlights displays Metallic")]
#[then("Highlights displays Metallic")]
#[then("Number displays 4")]
#[then("Soften displays 0.50")]
#[then("Noise Type shows Fractal")]
#[then("Used For shows Furniture")]
#[then("the Type control shows CMU")]
#[then("relief Type displays Based on Wood Grain")]
#[then("Type displays Based on Wood Grain and Amount displays 0.30")]
fn fields_show(world: &mut BddWorld, step: &Step) {
    for claim in step.value.split(" and ") {
        check_claim(world, claim);
    }
}

#[then("Application shows Brush and OK and Apply are enabled")]
#[then("Finish shows Matte and OK and Apply are enabled")]
#[then("Used For shows Furniture and OK and Apply are enabled")]
fn field_shows_and_waits(world: &mut BddWorld, step: &Step) {
    let claim = step.value.trim_end_matches(" and OK and Apply are enabled");
    check_claim(world, claim);
    windows::answer_is_enabled(world, true);
}

#[then("Horizontal Repeat shows None and Vertical Repeat remains Tile")]
fn repeats(world: &mut BddWorld) {
    lists::check(world, "Horizontal Repeat", "None");
    lists::check(world, "Vertical Repeat", "Tile");
}

#[given("Highlights is Non-Metallic")]
fn plain_highlights(world: &mut BddWorld) {
    lists::check(world, "Highlights", "Non-Metallic");
}

#[given("its Finish is High Gloss / Glazed")]
fn glazed(world: &mut BddWorld) {
    lists::check(world, "Finish", "High Gloss / Glazed");
}

#[given("its type is Ceramic, its finish is Matte, and Wavy Finish Bumps are enabled")]
fn wavy_ceramic(world: &mut BddWorld) {
    world.shell.appearance.section = Some("Ceramic".into());
    lists::check(world, "Type", "Ceramic");
    lists::check(world, "Finish", "Matte");
    form::expand(world, "Finish Bumps");
    lists::check(world, "Type", "Wavy");
    assert!(form::switch(world, "Finish Bumps").expect("switch").checked);
}

#[then("the Metal section shows Type Aluminum and Finish Polished")]
fn new_metal(world: &mut BddWorld) {
    lists::check(world, "Metal Type", "Aluminum");
    lists::check(world, "Metal Finish", "Polished");
}

#[then("the selected Type and Finish are shown in their controls")]
fn chosen_ceramic(world: &mut BddWorld) {
    lists::check(world, "Type", "Ceramic");
    lists::check(world, "Finish", "Matte");
}

#[then("the bump Type remains Wavy")]
fn still_wavy(world: &mut BddWorld) {
    lists::check(world, "Finish Bumps Type", "Wavy");
}

#[then("Water shows Type Swimming Pool and Wave Height")]
fn new_water(world: &mut BddWorld) {
    lists::check(world, "Type", "Swimming Pool");
    numbers::check(world, "Wave Height", "1.00");
}

#[then("a Color control appears with Tropical selected")]
fn sea_color(world: &mut BddWorld) {
    lists::check(world, "Color", "Tropical");
}

#[then("the Ceramic Appearance Editor shows Finish Matte")]
fn saved_matte(world: &mut BddWorld) {
    windows::await_window(world, &format!("{EDITOR}: Default Ceramic"));
    lists::check(world, "Finish", "Matte");
}

#[then("Type displays Vinyl and the cylinder preview remains visible")]
fn vinyl(world: &mut BddWorld) {
    lists::check(world, "Type", "Vinyl");
    super::looks::has_scene(world, "Cylinder");
}
