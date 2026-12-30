// SPDX-License-Identifier: GPL-2.0-only
//! A user creates an appearance and gives it the state that a scenario starts with.

use super::{
    form, lists, numbers, pictures, reopen,
    windows::{self, BROWSER, EDITOR},
    words::between,
};
use crate::{steps::shell::live_controls::eventually, world::BddWorld};
use cucumber::{gherkin::Step, given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/blank-metric-part.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
fn open_blank_part(world: &mut BddWorld) {
    world.shell.appearance = super::AppearanceMemory::default();
    crate::steps::shell::shared::open_fixture_live(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user creates a new Generic document appearance from the Appearance Browser")]
#[given("the user creates a new Ceramic document appearance from the Appearance Browser")]
#[given("the user creates a new Concrete document appearance from the Appearance Browser")]
#[given("the user creates a new Metallic Paint document appearance from the Appearance Browser")]
#[given("the user creates a new Plastic document appearance from the Appearance Browser")]
#[given("the user creates a new Wood document appearance from the Appearance Browser")]
fn created(world: &mut BddWorld, step: &Step) {
    // Some scenarios select a different appearance later, and a new part has none.
    windows::create(world, "Water");
    let kind = between(&step.value, "a new ", " document");
    windows::create(world, kind);
}

#[when("I choose Ceramic from the create-appearance menu")]
#[when("I choose Concrete from the create-appearance menu")]
#[when("I choose Mirror from the create-appearance menu")]
#[when("I choose New Generic Appearance from the create-appearance menu")]
fn create(world: &mut BddWorld, step: &Step) {
    let kind = windows::kind_in(&step.value).expect("a kind in the step");
    windows::create(world, kind);
}

#[when("I choose Glazing from the editor creation menu")]
#[when("I choose Masonry from the editor creation menu")]
#[when("I choose Metal from the editor creation menu")]
#[when("I choose Metallic Paint from the editor creation menu")]
#[when("I choose Plastic from the editor creation menu")]
#[when("I choose Solid Glass from the editor creation menu")]
#[when("I choose Stone from the editor creation menu")]
#[when("I choose Wall Paint from the editor creation menu")]
#[when("I choose Water from the editor creation menu")]
#[when("I choose Wood from the editor creation menu")]
#[when("I choose Duplicate from the editor creation menu")]
#[when("I choose Duplicate as Generic from the editor creation menu")]
fn create_from_editor(world: &mut BddWorld, step: &Step) {
    let row = between(&step.value, "choose ", " from");
    windows::create_from_editor(world, row);
}

#[then(expr = "the editor switches to a new appearance named {string}")]
#[then(expr = "a separate Appearance Editor opens for {string}")]
#[then(expr = "a document appearance named {string} opens in the Appearance Editor")]
fn editor_has_name(world: &mut BddWorld, name: String) {
    windows::await_window(world, &format!("{EDITOR}: {name}"));
}

#[then(expr = "the editor opens a new appearance named {string}")]
fn editor_has_new_name(world: &mut BddWorld, name: String) {
    editor_has_name(world, name);
}

#[then(expr = "a selected appearance named {string} is added to Document Appearances")]
#[then(expr = "a selected document appearance named {string} is created")]
fn row_is_selected(world: &mut BddWorld, name: String) {
    windows::browser_row(world, &name);
    assert_eq!(windows::edited_name(world), name);
}

#[then(expr = "a selected document appearance named {string} opens in the Appearance Editor")]
fn row_is_selected_and_open(world: &mut BddWorld, name: String) {
    row_is_selected(world, name);
}

#[then("the editor switches to a new appearance with a distinct name")]
fn copy_has_own_name(world: &mut BddWorld) {
    let source = reopen::edited(world);
    let copy = eventually("name of the copy", || {
        let name = windows::edited_name(world);
        (name != source)
            .then_some(name)
            .ok_or("expected a new name for the copy".into())
    });
    windows::browser_row(world, &copy);
    windows::browser_row(world, &source);
}

#[then("the Appearance Browser remains open")]
fn browser_stays(world: &mut BddWorld) {
    windows::await_window(world, BROWSER);
}

#[given("the user sets the Generic color to RGB 0, 128, 192")]
fn set_color(world: &mut BddWorld) {
    super::color_dialog::choose(world, "Color", [0, 128, 192]);
}

#[given("the user changes Generic Glossiness without applying the edit")]
fn change_glossiness(world: &mut BddWorld) {
    form::type_value(world, "Glossiness", "17");
    windows::answer_is_enabled(world, true);
}

#[given(expr = "the user changes the Generic appearance name to {string} and applies the edit")]
fn rename_and_apply(world: &mut BddWorld, name: String) {
    super::information::rename(world, &name);
    super::answers::apply(world);
}

#[given("the user changes Ceramic Finish to Matte and applies the change")]
fn matte_and_apply(world: &mut BddWorld) {
    lists::choose(world, "Finish", "Matte");
    super::answers::apply(world);
}

#[given(
    "the user sets Ceramic type to Ceramic, Finish to Matte, enables Wavy Finish Bumps and applies the changes"
)]
fn wavy_and_apply(world: &mut BddWorld) {
    lists::choose(world, "Type", "Ceramic");
    form::set_switch(world, "Finish Bumps", true);
    lists::check(world, "Type", "Wavy");
    world.shell.appearance.section = None;
    matte_and_apply(world);
}

#[given("the user sets Ceramic Finish to High Gloss / Glazed if needed")]
fn glazed_if_needed(world: &mut BddWorld) {
    lists::choose(world, "Finish", "High Gloss / Glazed");
}

#[given("the user changes Wood Used For from Flooring to Furniture without applying")]
#[given("I have changed Used For from Flooring to Furniture without applying")]
fn furniture_without_apply(world: &mut BddWorld) {
    lists::choose(world, "Used For", "Furniture");
    windows::answer_is_enabled(world, true);
}

#[given("the user checks Wood Relief Pattern if needed")]
fn relief_if_needed(world: &mut BddWorld) {
    form::set_switch(world, "Relief Pattern", true);
}

#[given("the user enables Self Illumination and selects Candle for Color Temperature")]
#[given("a Generic appearance has Self Illumination enabled")]
fn candle(world: &mut BddWorld) {
    form::set_switch(world, "Self Illumination", true);
    lists::choose(world, "Color Temperature", "Candle");
}

#[given("Color Temperature is Candle with value 1850.00")]
fn candle_value(world: &mut BddWorld) {
    lists::check(world, "Color Temperature", "Candle");
    numbers::check(world, "Color Temperature Value", "1850.00");
}

#[given("the user expands Cutouts and ensures it is unchecked with no image selected")]
#[given("Cutouts is expanded and unchecked with no image selected")]
#[given("the user ensures Bump is unchecked with no image selected")]
#[given("Bump is unchecked with no image selected")]
fn empty_effect(world: &mut BddWorld, step: &Step) {
    let section = if step.value.contains("Bump") {
        "Bump"
    } else {
        "Cutouts"
    };
    form::set_switch(world, section, false);
    form::expand(world, section);
    lists::check(world, "Image", "No image selected");
}

#[given("the user expands Self Illumination and ensures it is unchecked")]
#[given("Self Illumination is expanded and unchecked")]
fn expanded_illumination(world: &mut BddWorld) {
    form::set_switch(world, "Self Illumination", false);
    form::expand(world, "Self Illumination");
}

#[given("the user ensures the Wood Image slot contains its default image texture")]
fn oak(world: &mut BddWorld) {
    lists::check(world, "Image", "Oak.png");
    pictures::remember(world);
}
