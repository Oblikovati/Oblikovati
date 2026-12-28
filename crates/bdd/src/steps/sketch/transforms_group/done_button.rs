// SPDX-License-Identifier: GPL-2.0-only
//! The Done button of the open panel; other areas use the same step text (#4432).

use crate::{a11y::A11yNode, steps::expect, world::BddWorld};
use cucumber::when;

/// Sketch transform tool panels whose footer closes the command with `Cancel`.
const TRANSFORM_PANELS: [&str; 5] = ["Move", "Copy", "Rotate", "Scale", "Stretch"];

/// Click Done and see that the panel of the button closes. A different panel can stay open.
///
/// # Example
/// `done_button::click(world)`
#[when("Done is clicked")]
#[when("Done is clicked without editing a parameter")]
pub(super) fn click(world: &mut BddWorld) {
    let before = world.query_widgets().expect("accessible widgets");
    let label = if before.iter().any(|n| n.name == "Done") {
        "Done"
    } else if before
        .iter()
        .any(|n| n.role == "dialog" && TRANSFORM_PANELS.contains(&n.name.as_str()))
        && before.iter().any(|n| n.name == "Cancel")
    {
        "Cancel"
    } else {
        "Done"
    };
    let button = world
        .click_widget(label)
        .unwrap_or_else(|cause| panic!("click {label}: {cause}"));
    let panel = panel_of(&before, &button);
    let panel = panel.unwrap_or_else(|| panic!("{label} at {:?}: expected a panel", button.bounds));
    expect::dialog_absent(world, &panel.name);
}

/// The smallest dialog around the button.
fn panel_of<'a>(nodes: &'a [A11yNode], button: &A11yNode) -> Option<&'a A11yNode> {
    let [at_x, at_y] = button.center()?.map(i32::from);
    let around = |[x, y, width, height]: [i32; 4]| {
        (x..x + width).contains(&at_x) && (y..y + height).contains(&at_y)
    };
    let area = |node: &&A11yNode| node.bounds.map(|[_, _, w, h]| i32::from(w) * i32::from(h));
    let dialogs = nodes.iter().filter(|node| node.role == "dialog");
    dialogs
        .filter(|node| {
            node.bounds
                .is_some_and(|bounds| around(bounds.map(i32::from)))
        })
        .min_by_key(area)
}

#[cfg(test)]
#[path = "done_button_tests.rs"]
mod tests;
