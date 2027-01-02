// SPDX-License-Identifier: GPL-2.0-only
//! The Done button of the open panel; other areas use the same step text (#4432).

use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{click_node, eventually},
    },
    world::BddWorld,
};
use cucumber::when;

/// Sketch transform tool panels whose footer closes the command with `Cancel`.
const TRANSFORM_PANELS: [&str; 5] = ["Move", "Copy", "Rotate", "Scale", "Stretch"];

/// Click Done and see that the panel of the button closes. A different panel can stay open.
///
/// # Example
/// `done_button::click(world)`
#[when("Done is clicked")]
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

/// The Parameters window can cover the panel of the tool, which also has a Done button (rotate-12).
#[when("Done is clicked without editing a parameter")]
pub(in crate::steps::sketch) fn close_parameters(world: &mut BddWorld) {
    press_in_panel(world, "Done", Some("Parameters"));
}

/// Click Close of the open panel, and see that this panel closes. The window of the application has
/// a button with the same name, and that one ends the application (snap-to-grid-09).
///
/// # Example
/// `done_button::close_panel(world)`
pub(in crate::steps::sketch) fn close_panel(world: &mut BddWorld) {
    press_in_panel(world, "Close", None);
}

/// Click `button` of the panel `panel`, and see that this panel closes. A different open panel can
/// have a button with the same name.
///
/// # Example
/// `done_button::close_with(world, "Constraint Settings", "Cancel")`
pub(in crate::steps::sketch) fn close_with(world: &mut BddWorld, panel: &str, button: &str) {
    press_in_panel(world, button, Some(panel));
}

/// The panel `panel` shows the enabled button `button`.
///
/// # Example
/// `done_button::is_offered(world, "Application Options", "Close")`
pub(in crate::steps::sketch) fn is_offered(world: &BddWorld, panel: &str, button: &str) {
    eventually("button in a panel", || {
        let nodes = world.query_widgets()?;
        let found = button_in_panel(&nodes, button, Some(panel)).map(|_| ());
        found.ok_or_else(|| format!("button {button:?}: expected it in the open panel {panel:?}"))
    });
}

/// Click the button `name` of the panel `wanted`, or of the only panel that has it, and see that
/// this panel closes.
fn press_in_panel(world: &mut BddWorld, name: &str, wanted: Option<&str>) {
    let (button, panel) = eventually("button in a panel", || {
        let nodes = world.query_widgets()?;
        let found = button_in_panel(&nodes, name, wanted);
        found.ok_or_else(|| format!("button {name:?}: expected it in the open panel {wanted:?}"))
    });
    click_node(world, &button);
    expect::dialog_absent(world, &panel);
}

/// The enabled button `name` that is in a dialog, and the name of the dialog.
fn button_in_panel(
    nodes: &[A11yNode],
    name: &str,
    wanted: Option<&str>,
) -> Option<(A11yNode, String)> {
    let is_named = |node: &&A11yNode| node.role == "button" && node.name == name && node.enabled;
    nodes.iter().filter(is_named).find_map(|button| {
        let panel = panel_of(nodes, button)?;
        let is_wanted = wanted.is_none_or(|title| title == panel.name);
        is_wanted.then(|| (button.clone(), panel.name.clone()))
    })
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
