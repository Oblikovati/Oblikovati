// SPDX-License-Identifier: GPL-2.0-only
//! The parts of the two pattern panels that are equal (#4430). A step such as "the user reopen Edit
//! Pattern" names no kind, thus the window shows which pattern it is.

use super::ops;
use crate::{
    steps::{expect, shell::browser_tree::tree},
    world::BddWorld,
};

pub(super) const CIRCULAR: &str = "Circular Pattern";
pub(super) const RECTANGULAR: &str = "Rectangular Pattern";
/// The rule for the copies at a boundary that needs a base point.
pub(super) const BASE_POINTS: &str = "Include Base Points";

/// The title of the panel, and the start of the browser rows, of the pattern in the window.
///
/// # Example
/// `pattern_panel::title(world)`
pub(super) fn title(world: &BddWorld) -> &'static str {
    let nodes = world.query_widgets().expect("widgets of the window");
    let is_circular = |name: &str| {
        let number = name.strip_prefix(CIRCULAR);
        number.is_some_and(|number| number.chars().all(|digit| digit.is_ascii_digit()))
    };
    let mut names = nodes.iter().map(|node| node.name.as_str());
    [RECTANGULAR, CIRCULAR][usize::from(names.any(is_circular))]
}

/// Click OK, and see that the panel closes.
///
/// # Example
/// `pattern_panel::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    close_with(world, "OK");
}

/// Click Cancel, and see that the panel closes.
///
/// # Example
/// `pattern_panel::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    close_with(world, "Cancel");
}

fn close_with(world: &mut BddWorld, button: &str) {
    let title = title(world);
    ops::click_ui(world, button);
    expect::panel_open(world, &[title], false);
}

/// Choose Edit Pattern in the browser menu of the pattern `number`.
///
/// # Example
/// `pattern_panel::edit(world, 1)`
pub(super) fn edit(world: &mut BddWorld, number: usize) {
    let title = title(world);
    let row = format!("{title}{number}");
    tree::choose_in_menu(world, &row, "Edit Pattern");
    expect::panel_open(world, &[title], true);
}

/// Choose Edit Pattern for the pattern with the largest number.
///
/// # Example
/// `pattern_panel::edit_last(world)`
pub(super) fn edit_last(world: &mut BddWorld) {
    let title = title(world);
    let nodes = world.query_widgets().expect("widgets of the window");
    let numbers = nodes
        .iter()
        .filter_map(|node| node.name.strip_prefix(title));
    let last = numbers.filter_map(|number| number.parse().ok()).max();
    edit(world, last.expect("browser: expected a pattern"));
}

/// Choose the rule for the copies at the boundary.
///
/// # Example
/// `pattern_panel::choose_inclusion(world, "Include Centroids")`
pub(super) fn choose_inclusion(world: &mut BddWorld, name: &str) {
    let clicked = world.click_widget_with_role(name, "radio button");
    clicked.unwrap_or_else(|cause| panic!("inclusion choice {name:?}: {cause}"));
    expect::radio_chosen(world, name);
}
