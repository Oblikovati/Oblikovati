// SPDX-License-Identifier: GPL-2.0-only
//! Opens the live Edit Feature panel of a feature from its row in the Model Browser (#4405).

use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        part::panel_scroll::reveal,
        shell::live_controls::{click, control, eventually},
    },
    world::BddWorld,
};

/// Open the Edit Feature panel of `name` from the context menu of its browser row.
///
/// # Example
/// `edit_panel::open(world, "Blend1");`
pub(super) fn open(world: &mut BddWorld, name: &str) {
    world
        .right_click_widget(name)
        .unwrap_or_else(|e| panic!("right-click {name:?} in Model Browser: {e}"));
    world
        .click_widget_with_role("Edit Feature", "list item")
        .unwrap_or_else(|e| panic!("click Edit Feature on {name:?}: {e}"));
    expect::dialog_open(world, true);
}

/// Click `button` in the open panel, and make sure that the panel closes.
///
/// # Example
/// `edit_panel::close_with(world, "Cancel");`
pub(super) fn close_with(world: &mut BddWorld, button: &str) {
    world
        .click_widget(button)
        .unwrap_or_else(|e| panic!("click {button:?} in the Edit Feature panel: {e}"));
    expect::dialog_open(world, false);
}

/// Edit the feature `name`: set the list `field` to `option` and accept the panel.
///
/// # Example
/// `edit_panel::set_choice(world, "Blend1", "Parametrization", "Chord");`
pub(super) fn set_choice(world: &mut BddWorld, name: &str, field: &str, option: &str) {
    open(world, name);
    set_open_choice(world, field, option);
    close_with(world, "OK");
}

/// The option in an open list, or the radio button of a field that shows all its options.
fn option_node(world: &BddWorld, option: &str) -> Result<A11yNode, String> {
    control(world, "list item", option).or_else(|cause| {
        let radio = control(world, "radio button", option);
        radio.map_err(|other| format!("{cause}; {other}"))
    })
}

/// Scroll the panel to `field` when the other fields hide it, as a user does.
///
/// # Example
/// `edit_panel::show_field(world, "Pitch");`
pub(crate) fn show_field(world: &mut BddWorld, field: &str) {
    let nodes = world.query_widgets().expect("query widgets");
    let is_it = |node: &A11yNode| node.name == field && node.center().is_some();
    if !nodes.iter().any(is_it) {
        reveal(world, field);
    }
}

/// Set the list `field` of the open panel to `option`, and leave the panel open.
///
/// # Example
/// `edit_panel::set_open_choice(world, "Continuity", "G0");`
pub(crate) fn set_open_choice(world: &mut BddWorld, field: &str, option: &str) {
    show_field(world, field);
    world
        .click_widget(field)
        .unwrap_or_else(|e| panic!("set {field:?} to {option:?}: open the list: {e}"));
    // Only the complete name is the option: before the list opens, a search for "XZ" gives the row
    // "XZ Plane" of the Model Browser, and that click closes the list without a choice (#4405).
    let node = eventually("option of the field", || option_node(world, option));
    click(world, &node.role, option);
    expect::field_value(world, field, option);
}

/// The options of the list `field` in the open panel, in the order of the window. The list closes.
///
/// # Example
/// `edit_panel::options_of(world, "Continuity");`
pub(crate) fn options_of(world: &mut BddWorld, field: &str) -> Vec<String> {
    show_field(world, field);
    let before = list_items(world);
    let clicked = world.click_widget(field);
    clicked.unwrap_or_else(|cause| panic!("the list {field:?} does not open: {cause}"));
    let options = eventually("options of the list", || {
        let mut shown = list_items(world);
        shown.retain(|name| !before.contains(name));
        (!shown.is_empty())
            .then_some(shown)
            .ok_or_else(|| format!("{field:?}: expected a list with options"))
    });
    super::shared::send_key(world, "Escape");
    options
}

fn list_items(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().expect("query widgets");
    let items = nodes.into_iter().filter(|node| node.role == "list item");
    items.map(|node| node.name).collect()
}
