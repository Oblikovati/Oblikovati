// SPDX-License-Identifier: GPL-2.0-only
//! The choice of an option in the list of a tool panel, with the mouse (#4434).

use super::{helpers::wait_for_widget, view_ui::panel_offers};
use crate::{KEYSYM_CONTROL_L, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const OPENING_TIME: Duration = Duration::from_secs(3);
const TYPING_TIME: Duration = Duration::from_secs(10);
const OPEN_SECTION_TIME: Duration = Duration::from_millis(700);

/// Open the list of the field and click one of its options.
pub(crate) fn choose_option(world: &mut BddWorld, label: &str, option: &str) {
    open_options(world, label);
    choose_in_open_list(world, option);
    expect::field_value(world, label, option);
}

/// Show the fields of a panel section. A section that the user opened before stays open.
pub(crate) fn open_section(world: &mut BddWorld, title: &str, first_field: &str) {
    let _ = wait_for_widget(world, title);
    // An open section shows its fields some frames after its title, and a click then closes it.
    let nodes = || world.query_widgets().unwrap_or_default();
    let is_open = || nodes().iter().any(|node| node.name == first_field);
    if wait_for(OPEN_SECTION_TIME, || is_open().then_some(())).is_none() {
        crate::steps::shell::shared::click_control(world, title);
    }
    // A panel that opens again keeps its scroll position, and the fields can stand above it.
    panel_offers(world, &[first_field]);
}

/// Replace the text of a field with the keyboard.
pub(crate) fn enter_text(world: &mut BddWorld, label: &str, text: &str) {
    let _ = wait_for_widget(world, label);
    let clicked = world.click_widget_with_role(label, "text");
    clicked.unwrap_or_else(|cause| panic!("field {label:?}: {cause}"));
    replace_text(world, label, text);
}

/// Type a text in the field that has the keyboard, and wait until the field shows it.
pub(crate) fn replace_text(world: &mut BddWorld, label: &str, text: &str) {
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
pub(crate) fn open_options(world: &mut BddWorld, label: &str) {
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
pub(crate) fn choose_in_open_list(world: &mut BddWorld, name: &str) {
    wait_until_still(world, name);
    let clicked = world.click_widget_with_role(name, "list item");
    clicked.unwrap_or_else(|cause| panic!("list row {name:?}: {cause}"));
}

/// A list that opens has its final place only after some frames.
fn wait_until_still(world: &BddWorld, name: &str) {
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
