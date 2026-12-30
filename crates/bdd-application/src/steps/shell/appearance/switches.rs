// SPDX-License-Identifier: GPL-2.0-only
//! The check boxes of the optional sections, and the controls that they enable.

use super::{
    form, lists, pictures,
    windows::{self, CHOOSER},
    words::{between, names},
};
use crate::{steps::shell::live_controls::eventually, world::BddWorld};
use cucumber::{gherkin::Step, given, then, when};

/// The names of the optional sections, a longer name before its part.
const SECTIONS: [&str; 13] = [
    "Finish Bumps",
    "Self Illumination",
    "Relief Pattern",
    "Reflectivity",
    "Transparency",
    "Weathering",
    "Cutouts",
    "Flecks",
    "Pearl",
    "Stain",
    "Noise",
    "Bump",
    "Tint",
];

/// The sections of a claim, each with the state that follows it; `None` accepts both states.
fn claims(text: &str) -> Vec<(&'static str, Option<bool>)> {
    let mut found = Vec::new();
    let mut waiting = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let section = SECTIONS.into_iter().find(|name| rest.starts_with(name));
        if let Some(name) = section {
            waiting.push(name);
        }
        let states = [("unchecked", Some(false)), ("checked", Some(true))];
        let state = states.into_iter().find(|(word, _)| rest.starts_with(word));
        if let Some((_, state)) = state {
            found.extend(waiting.drain(..).map(|name| (name, state)));
        }
        let word = section
            .map_or(1, str::len)
            .max(state.map_or(1, |(word, _)| word.len()));
        rest = &rest[word..];
    }
    found.extend(waiting.into_iter().map(|name| (name, None)));
    found
}

fn check(world: &BddWorld, title: &str, wanted: Option<bool>) {
    eventually("check box of a section", || {
        let node = form::switch(world, title)?;
        let is_right = wanted.is_none_or(|wanted| node.checked == wanted);
        let message = || format!("{title}: expected {wanted:?}, got {}", node.checked);
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then("Tint is unchecked")]
#[then("Tint is a separate optional section")]
#[then("Finish Bumps, Relief Pattern and Tint are separate optional sections")]
#[then("Relief Pattern, Cutouts and Tint are separate unchecked sections")]
#[then("Finish Bumps and Tint are unchecked and Relief Pattern is checked")]
#[then("Finish Bumps, Relief Pattern and Tint are unchecked optional sections")]
#[then("Flecks and Pearl are checked and Tint is unchecked")]
#[then("Relief Pattern and Tint are unchecked optional sections")]
#[then("Relief Pattern is checked and Tint is unchecked")]
#[then("Stain and Tint are unchecked and Relief Pattern is checked")]
#[then("Tint is a separate unchecked section")]
#[then("Bump remains checked")]
#[then("Reflectivity remains unchecked")]
#[then("Weathering has a separate enable checkbox")]
#[given("Reflectivity is unchecked")]
#[given("Transparency is unchecked")]
#[given("Finish Bumps is unchecked")]
#[given("Relief Pattern is unchecked")]
#[given("Relief Pattern is checked")]
#[given("Noise is unchecked")]
fn switches_are(world: &mut BddWorld, step: &Step) {
    let claims = claims(&step.value);
    assert!(!claims.is_empty(), "{:?}: expected a section", step.value);
    for (title, wanted) in claims {
        check(world, title, wanted);
    }
}

#[given(regex = r"^the (Cutouts|Self Illumination|Bump|Tint) effect is unchecked$")]
fn effect_is_off(world: &mut BddWorld, title: String) {
    check(world, &title, Some(false));
}

#[given("a wood appearance has Stain unchecked")]
fn stain_is_off(world: &mut BddWorld) {
    check(world, "Stain", Some(false));
}

#[then("the effect remains unchecked")]
fn section_stays_off(world: &mut BddWorld) {
    let title = world.shell.appearance.section.clone();
    check(world, &title.expect("a section in hand"), Some(false));
}

#[then("Finish Bumps has no separate enable checkbox")]
fn no_switch(world: &mut BddWorld) {
    form::header(world, "Finish Bumps");
    assert!(form::switch(world, "Finish Bumps").is_err());
}

#[then("Finish Bumps is checked and expanded")]
fn on_and_open(world: &mut BddWorld) {
    check(world, "Finish Bumps", Some(true));
    assert_eq!(form::header(world, "Finish Bumps").value, "Expanded");
    world.shell.appearance.section = Some("Finish Bumps".into());
}

#[then("its Waves section is collapsed")]
fn waves_are_closed(world: &mut BddWorld) {
    assert_eq!(form::header(world, "Waves").value, "Collapsed");
}

#[when(regex = r"^I expand (Cutouts|Self Illumination|Bump|Tint)$")]
fn expand_effect(world: &mut BddWorld, title: String) {
    form::expand(world, &title);
}

#[when("I expand Reflectivity")]
#[when("I expand Finish Bumps")]
#[when("I expand Relief Pattern")]
#[when("I expand Flecks")]
#[when("I expand Pearl")]
#[when("I expand the Waves section")]
fn expand(world: &mut BddWorld, step: &Step) {
    let title = between(&step.value, "expand ", " section");
    form::expand(world, title.trim_start_matches("the "));
}

#[when("I enable Reflectivity")]
#[when("I enable Finish Bumps")]
#[when("I enable Cutouts")]
#[when("I enable Noise")]
#[when("I enable Self Illumination")]
#[when("I enable Stain")]
#[when("I enable Tint")]
#[when("I expand and enable Transparency")]
fn enable(world: &mut BddWorld, step: &Step) {
    pictures::remember(world);
    form::set_switch(world, between(&step.value, "enable ", ""), true);
}

#[when("I uncheck Cutouts")]
fn disable(world: &mut BddWorld) {
    pictures::remember(world);
    form::set_switch(world, "Cutouts", false);
}

#[when("I enable Bump and cancel the image file chooser")]
fn enable_without_picture(world: &mut BddWorld) {
    form::set_switch(world, "Bump", true);
    windows::press(world, CHOOSER, "Cancel");
    windows::await_closed(world, CHOOSER);
}

#[when("I select Matte and enable Finish Bumps")]
fn matte_with_bumps(world: &mut BddWorld) {
    lists::pick(world, "Matte");
    form::set_switch(world, "Finish Bumps", true);
}

/// Wait until the fields have the state; "Image slot" and "Amount control" name a field.
fn fields_are(world: &BddWorld, fields: &[&str], enabled: bool) {
    for label in fields {
        let label = label.trim_end_matches(" slot").trim_end_matches(" control");
        eventually("state of a field", || {
            let node = form::find(world, label)?;
            let message = || format!("{label}: expected enabled = {enabled}");
            (node.enabled == enabled).then_some(()).ok_or_else(message)
        });
    }
}

#[then(regex = r"^the section shows disabled (.+) controls$")]
fn section_shows_gray(world: &mut BddWorld, fields: String) {
    fields_are(world, &names(&fields), false);
}

#[then("Direct and Oblique controls are visible but disabled")]
#[then("Direct and Oblique controls become enabled")]
#[then("its Type and Amount controls are disabled")]
#[then("its Type and Amount controls become enabled")]
#[then("its Image slot and Amount control are disabled")]
#[then("Filter Color, Luminance and Color Temperature become enabled")]
fn controls_are(world: &mut BddWorld, step: &Step) {
    let text = step.value.trim_start_matches("its ");
    let fields = text.split(" controls").next().unwrap_or(text);
    let fields = fields.split(" become").next().unwrap_or(fields);
    let fields = fields.split(" are ").next().unwrap_or(fields);
    fields_are(world, &names(fields), !text.contains("disabled"));
}

#[then("the Tint Color control is enabled")]
#[then("the Tint Color control is visible but disabled")]
fn tint_color_is(world: &mut BddWorld, step: &Step) {
    fields_are(world, &["Tint Color"], !step.value.contains("disabled"));
}

#[then("Levels becomes enabled")]
#[then("Levels is disabled when Noise Type is Regular")]
fn levels_are(world: &mut BddWorld, step: &Step) {
    let is_regular = step.value.contains("Regular");
    lists::check(
        world,
        "Noise Type",
        if is_regular { "Regular" } else { "Fractal" },
    );
    fields_are(world, &["Levels"], !is_regular);
}

#[then("Cutouts remains checked and its empty Image slot is enabled")]
fn cutouts_wait_for_picture(world: &mut BddWorld) {
    check(world, "Cutouts", Some(true));
    lists::check(world, "Image", "No image selected");
    fields_are(world, &["Image"], true);
}

#[then("Edit Image and Remove Image are disabled")]
#[then("Edit Speckle and Remove Speckle are available")]
fn image_commands_are(world: &mut BddWorld, step: &Step) {
    let enabled = step.value.ends_with("available");
    let commands = names(step.value.split(" are ").next().unwrap_or_default());
    let rows = lists::rows(world);
    for name in commands {
        let row = rows.iter().find(|row| row.name == name);
        let row = row.unwrap_or_else(|| panic!("menu row {name:?}: expected it, got {rows:?}"));
        assert_eq!(row.enabled, enabled, "menu row {name:?}");
    }
}
