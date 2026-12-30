// SPDX-License-Identifier: GPL-2.0-only
//! The choice of an option in the list of a tool panel, with the mouse (#4434).

use crate::input_actions::KEYSYM_CONTROL_L;
use crate::steps::drawing::helpers::wait_for_widget;
use crate::steps::expect;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub const OPENING_TIME: Duration = Duration::from_secs(3);

pub const TYPING_TIME: Duration = Duration::from_secs(10);

/// Open the list of the field and click one of its options.
pub fn choose_option(world: &mut BddWorld, label: &str, option: &str) {
    open_options(world, label);
    choose_in_open_list(world, option);
    expect::field_value(world, label, option);
}

/// Replace the text of a field with the keyboard.
pub fn enter_text(world: &mut BddWorld, label: &str, text: &str) {
    let _ = wait_for_widget(world, label);
    let clicked = world.click_widget_with_role(label, "text");
    clicked.unwrap_or_else(|cause| panic!("field {label:?}: {cause}"));
    replace_text(world, label, text);
}

/// Type a text in the field that has the keyboard, and wait until the field shows it.
pub fn replace_text(world: &mut BddWorld, label: &str, text: &str) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'))
        .unwrap_or_else(|cause| panic!("select the text of {label:?}: {cause}"));
    world
        .type_text(text)
        .unwrap_or_else(|cause| panic!("type {text:?} in {label:?}: {cause}"));
    // The application reads the keys of a long text during some more frames.
    let _ = wait_for(TYPING_TIME, || {
        let nodes = world.query_widgets().ok()?;
        nodes.iter().find(|node| node.value == text).map(|_| ())
    });
    expect::field_value(world, label, text);
}

/// Open the list of the field.
pub fn open_options(world: &mut BddWorld, label: &str) {
    let _ = wait_for_widget(world, label);
    // The wheel of the mouse shows a field that is below the edge of its panel.
    let shown = world.hover_widget(label);
    shown.unwrap_or_else(|cause| panic!("the list {label:?}: {cause}"));
    choose_in_open_list(world, label);
}

/// Click one row of the list that is open.
///
/// # Example
/// `choose_in_open_list(world, "Spherical")`
pub fn choose_in_open_list(world: &mut BddWorld, name: &str) {
    wait_until_still(world, name);
    let clicked = world.click_widget_with_role(name, "list item");
    clicked.unwrap_or_else(|cause| panic!("list row {name:?}: {cause}"));
}

/// A list that opens has its final place only after some frames.
pub fn wait_until_still(world: &BddWorld, name: &str) {
    let mut before = None;
    let still = wait_for(OPENING_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let row = nodes
            .iter()
            .rfind(|n| n.role == "list item" && n.name == name)?;
        let same = row.bounds.is_some() && before == row.bounds;
        before = row.bounds;
        same.then_some(())
    });
    assert!(
        still.is_some(),
        "list row {name:?}: expected it on the screen"
    );
}
