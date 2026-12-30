// SPDX-License-Identifier: GPL-2.0-only
//! OK, Apply, and the end of an edit.

use super::{
    form, lists, pictures, reopen,
    windows::{self, CHOOSER, EDITOR, QUESTION, TEXTURE},
};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

/// Press Apply and wait until the document has the changes.
pub(super) fn apply(world: &mut BddWorld) {
    windows::press(world, EDITOR, "Apply");
    windows::answer_is_enabled(world, false);
}

#[given("a new generic appearance is open in the Appearance Editor")]
#[given("a generic document appearance is open in the Appearance Editor")]
#[given("a document appearance is open in the Appearance Editor")]
#[given("a newly created ceramic appearance is open in the Appearance Editor")]
#[given("a ceramic appearance is open in the Appearance Editor")]
#[given("a new concrete appearance is open in the Appearance Editor")]
#[given("a Generic appearance is open in the Appearance Editor")]
#[given("a Generic document appearance is open in the Appearance Editor")]
#[given("a metallic paint appearance is open in the Appearance Editor")]
#[given("a newly created Ceramic document appearance is open in the Appearance Editor")]
#[given("a wood appearance is open in the Appearance Editor")]
#[given("a wood appearance with an image texture is open in the Appearance Editor")]
#[given("the MCAD Software has a Generic appearance open in the Appearance Editor")]
#[given("the MCAD Software has a new Generic appearance open in the Appearance Editor")]
#[given("the MCAD Software has a newly created Generic appearance open in the Appearance Editor")]
#[given("the MCAD Software has a newly created Plastic appearance open in the Appearance Editor")]
#[given("the MCAD Software has a newly created Wood appearance open in the Appearance Editor")]
fn editor_is_open(world: &mut BddWorld, step: &Step) {
    let name = windows::await_window(world, EDITOR).name;
    let kind = windows::kind_in(&step.value);
    let is_kind = kind.is_none_or(|kind| form::header(world, main_section(kind)).enabled);
    assert!(is_kind, "{name}: expected the kind of {:?}", step.value);
}

/// The first section has the name of the kind.
pub(super) fn main_section(kind: &'static str) -> &'static str {
    kind
}

#[given("an applied appearance is open in the Appearance Editor")]
#[given("an applied ceramic appearance is open in the Appearance Editor")]
#[then("OK and Apply are disabled before edits")]
#[then("OK and Apply are disabled until another edit")]
fn nothing_to_apply(world: &mut BddWorld) {
    windows::answer_is_enabled(world, false);
}

#[given("it has unapplied appearance edits")]
#[then("OK and Apply are enabled in the Appearance Editor")]
fn changes_wait(world: &mut BddWorld) {
    windows::answer_is_enabled(world, true);
}

#[when("I choose Apply")]
#[when("I choose Apply in the Appearance Editor")]
fn choose_apply(world: &mut BddWorld) {
    let editor = windows::active_editor(world);
    world.shell.appearance.edited = Some(windows::edited_name(world));
    windows::press(world, editor, "Apply");
}

#[when("I dismiss the menu and click Apply")]
fn dismiss_and_apply(world: &mut BddWorld) {
    lists::dismiss(world);
    choose_apply(world);
}

#[when("I close the Texture Editor and click Apply in the Appearance Editor")]
fn close_texture_and_apply(world: &mut BddWorld) {
    windows::close(world, TEXTURE);
    windows::await_closed(world, TEXTURE);
    choose_apply(world);
}

#[when("I close the Appearance Editor")]
fn close_editor(world: &mut BddWorld) {
    windows::close(world, EDITOR);
}

#[then("the Appearance Editor closes")]
fn editor_closes(world: &mut BddWorld) {
    windows::await_closed(world, EDITOR);
}

#[then("the Appearance Editor remains open")]
fn editor_stays(world: &mut BddWorld) {
    windows::await_closed(world, CHOOSER);
    windows::await_window(world, EDITOR);
}

#[then(expr = "the Appearance Editor remains open with {string} in its title")]
fn title_has_name(world: &mut BddWorld, name: String) {
    windows::await_window(world, &format!("{EDITOR}: {name}"));
}

#[then("a Save Edits question offers Yes, No and Cancel")]
#[then("the MCAD Software asks whether to save the edits")]
fn question_is_open(world: &mut BddWorld) {
    for answer in ["Yes", "No", "Cancel"] {
        assert!(windows::control(world, QUESTION, "button", answer).enabled);
    }
}

#[when("I choose Cancel in the question")]
#[when("I choose Yes in the Save Edits question")]
fn answer_question(world: &mut BddWorld, step: &Step) {
    let answer = if step.value.contains("Yes") {
        "Yes"
    } else {
        "Cancel"
    };
    windows::press(world, QUESTION, answer);
    windows::await_closed(world, QUESTION);
}

#[then("the question and Appearance Editor close")]
fn question_and_editor_close(world: &mut BddWorld) {
    windows::await_closed(world, QUESTION);
    windows::await_closed(world, EDITOR);
}

#[then("its pending edits remain visible")]
fn edit_stays_visible(world: &mut BddWorld) {
    super::numbers::check(world, "Glossiness", "17");
    changes_wait(world);
}

#[then("the editor stays open and shows Epoxy")]
fn epoxy_stays(world: &mut BddWorld) {
    windows::await_window(world, EDITOR);
    lists::check(world, "Sealant", "Epoxy");
}

#[then("the preview changes")]
fn preview_changes_generic(world: &mut BddWorld) {
    if windows::window(world, EDITOR).is_some() {
        pictures::await_change(world, pictures::PREVIEW);
        return;
    }
    crate::steps::expect::text_shown(world, &["OK"]);
}

#[then("the appearance preview changes")]
#[then("the appearance preview updates")]
#[then("the appearance preview changes to a reflective surface")]
#[then("the preview changes to show transparency")]
#[then("the preview displays the changed finish")]
#[then("the appearance preview reflects the displayed fade")]
fn preview_changes(world: &mut BddWorld) {
    pictures::await_change(world, pictures::PREVIEW);
}

#[then("the appearance preview changes and OK and Apply are enabled")]
fn preview_changes_and_waits(world: &mut BddWorld) {
    preview_changes(world);
    changes_wait(world);
}

#[then("the new appearance retains the visible type, finish and bump settings")]
fn copy_keeps_values(world: &mut BddWorld) {
    world.shell.appearance.section = Some("Ceramic".into());
    lists::check(world, "Type", "Ceramic");
    lists::check(world, "Finish", "Matte");
    form::expand(world, "Finish Bumps");
    assert!(form::switch(world, "Finish Bumps").expect("switch").checked);
    lists::check(world, "Type", "Wavy");
}

#[then("the editor shows Generic appearance controls")]
fn copy_is_generic(world: &mut BddWorld) {
    form::header(world, "Generic");
    for label in ["Color", "Image", "Glossiness", "Highlights"] {
        form::field(world, label);
    }
}

#[then("the preview resembles the source appearance")]
fn copy_looks_the_same(world: &mut BddWorld) {
    let source = pictures::before(world, pictures::PREVIEW);
    pictures::await_look(world, pictures::PREVIEW, |copy| {
        let apart = copy.difference(&source);
        (apart > 20.).then(|| format!("expected the look of the source, got {apart:.1}"))
    });
    reopen::edited(world);
}
