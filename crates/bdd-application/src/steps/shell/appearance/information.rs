// SPDX-License-Identifier: GPL-2.0-only
//! The name and the texts of the appearance.

use super::{
    form,
    windows::{self, EDITOR},
};
use crate::world::BddWorld;
use cucumber::{then, when};

const NAME: &str = "Appearance Name";

pub(super) fn rename(world: &mut BddWorld, name: &str) {
    form::press(world, NAME);
    world
        .key_combo(&[crate::KEYSYM_CONTROL_L], u32::from(b'a'))
        .expect("select the old name");
    world.type_text(name).expect("type the name");
    world.tap_key("Enter").expect("accept the name");
    windows::await_window(world, &format!("{EDITOR}: {name}"));
    world.shell.appearance.edited = Some(name.to_owned());
}

#[when(expr = "I change its name to {string}")]
fn change_name(world: &mut BddWorld, name: String) {
    rename(world, &name);
}

#[when("I expand Information")]
fn expand_information(world: &mut BddWorld) {
    form::expand(world, "Information");
}

#[then("I see Name, Description and Keywords fields")]
fn has_texts(world: &mut BddWorld) {
    for label in ["Name", "Description", "Keywords"] {
        let field = windows::control(world, EDITOR, "text", label);
        assert!(
            field.enabled,
            "{label}: expected a field that the user can edit"
        );
    }
}

#[then("I see the appearance Type and Source")]
fn has_facts(world: &mut BddWorld) {
    windows::control(world, EDITOR, "label", "Type: Generic");
    windows::control(world, EDITOR, "label", "Source: Document");
}

#[then("the appearance name is also shown above the property sections")]
fn name_is_above(world: &mut BddWorld) {
    let top = windows::control(world, EDITOR, "text", NAME);
    let name = windows::control(world, EDITOR, "text", "Name");
    assert_eq!(top.value, name.value);
    let height = |node: crate::a11y::A11yNode| node.center().expect("a field on the screen")[1];
    assert!(height(top) < height(form::header(world, "Information")));
}

#[then("the Appearance Editor opens with a preview and an editable name")]
#[then("the editor shows a shaded preview and an editable appearance name")]
fn preview_and_name(world: &mut BddWorld) {
    let name = windows::control(world, EDITOR, "text", NAME);
    assert!(name.enabled && !name.value.is_empty());
    super::pictures::await_look(world, super::pictures::PREVIEW, |picture| {
        let contrast = picture.contrast();
        (contrast < 1.).then(|| format!("expected shades on the body, got {contrast:.1}"))
    });
}
