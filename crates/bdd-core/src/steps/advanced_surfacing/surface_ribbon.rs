// SPDX-License-Identifier: GPL-2.0-only
//! Start a tool with its button on the Surface tab of the ribbon (#4405).

use crate::{
    a11y::A11yNode,
    steps::{
        expect::label_shown,
        shell::live_controls::{click_node, nodes},
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const TAB: &str = "Surface";
/// Time in which the ribbon shows the buttons of a tab or of an open panel.
const BUTTONS_SHOW: Duration = Duration::from_millis(1000);
/// The end of the name of a button that opens a collapsed panel.
const PANEL: &str = " panel";

/// Open the Surface tab and click the button `label`, also when its panel is collapsed.
///
/// # Example
/// `click_surface_tool(world, "Set Pivot")`
pub fn click_surface_tool(world: &mut BddWorld, label: &str) {
    label_shown(world, TAB);
    let tab = button(world, TAB).unwrap_or_else(|| panic!("ribbon tab {TAB:?} is not shown"));
    click_node(world, &tab);
    let shown = button(world, label).or_else(|| in_collapsed_panel(world, label));
    let shown = shown.unwrap_or_else(|| {
        panic!("start surfacing tool {label:?}: no command and no button on the {TAB} tab has this name")
    });
    click_node(world, &shown);
}

/// The button in the first collapsed panel that has it. The other panels are closed again.
fn in_collapsed_panel(world: &mut BddWorld, label: &str) -> Option<A11yNode> {
    for closed in collapsed_panels(&nodes(world)) {
        click_node(world, &closed);
        if let Some(found) = button(world, label) {
            return Some(found);
        }
        click_node(world, &closed);
    }
    None
}

fn button(world: &BddWorld, label: &str) -> Option<A11yNode> {
    wait_for(BUTTONS_SHOW, || {
        let shown = nodes(world);
        let mut same_name = shown.into_iter().filter(|node| node.name == label);
        same_name.find(|node| node.center().is_some())
    })
}

/// A narrow window shows one button for a panel instead of its commands. The name of an expanded
/// panel is a label.
fn collapsed_panels(shown: &[A11yNode]) -> Vec<A11yNode> {
    let is_closed = |node: &&A11yNode| node.role.ends_with("button") && !node.checked;
    let panels = shown.iter().filter(|node| node.name.ends_with(PANEL));
    let visible = panels.filter(|node| node.center().is_some());
    visible.filter(is_closed).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, role: &str) -> A11yNode {
        A11yNode {
            name: name.into(),
            role: role.into(),
            bounds: Some([10, 20, 40, 20]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        }
    }

    #[test]
    fn only_a_closed_button_with_the_name_of_a_panel_is_a_collapsed_panel() {
        let shown = [
            node("Create panel", "label"),
            node("Modify panel", "button"),
            node("Trim", "button"),
        ];
        assert_eq!(collapsed_panels(&shown), [shown[1].clone()]);
    }
}
