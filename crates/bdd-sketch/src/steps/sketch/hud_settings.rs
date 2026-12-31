// SPDX-License-Identifier: GPL-2.0-only
//! Mouse work in the window HUD Settings, and checks of its controls (#4430).

use super::{shared::click_ui, transforms_group::done_button};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{click_node, eventually, nodes},
    },
    world::BddWorld,
};
use oblikovati_bdd_core::steps::part::panel_scroll::reveal;

const PANEL: &str = "HUD Settings";
pub(super) const CARTESIAN: &str = "Cartesian Coordinates";
pub(super) const POLAR: &str = "Polar Coordinates";

/// The two inputs of the window. Each one has a check box and the two coordinate modes below it.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Pointer,
    Dimension,
}

impl Input {
    pub(super) const ALL: [Self; 2] = [Self::Pointer, Self::Dimension];

    pub(super) fn label(self) -> &'static str {
        ["Enable Pointer Input", "Enable Dimension Input"][self as usize]
    }
}

/// HUD Settings is open, or it is closed.
///
/// # Example
/// `hud_settings::is_open(world, true)`
pub(super) fn is_open(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[PANEL], open);
}

/// Open the window from the page Sketch of the open Application Options.
///
/// # Example
/// `hud_settings::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    reveal(world, PANEL);
    click_ui(world, PANEL);
    is_open(world, true);
}

/// Close the window and drop its changes. The options below it have a button with the same name.
///
/// # Example
/// `hud_settings::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    done_button::close_with(world, PANEL, "Cancel");
}

/// Turn the input on when it is off, and choose its coordinate mode.
///
/// # Example
/// `hud_settings::choose(world, Input::Dimension, POLAR)`
pub(super) fn choose(world: &mut BddWorld, input: Input, mode: &str) {
    let label = input.label();
    let state = world.find_widget(label);
    if !state.expect("the check box of the input").checked {
        click_ui(world, label);
    }
    expect::widget_checked(world, &[label], true);
    let button = mode_button(world, input, mode);
    click_node(world, &button);
    has_mode(world, input, mode);
}

/// Accept the modes that the user chose, and open the window again: Cancel must bring them back.
///
/// # Example
/// `hud_settings::keep_as_start(world)`
pub(super) fn keep_as_start(world: &mut BddWorld) {
    done_button::close_with(world, PANEL, "OK");
    open(world);
}

/// Click the check box of an input that is on.
///
/// # Example
/// `hud_settings::turn_off(world, Input::Pointer)`
pub(super) fn turn_off(world: &mut BddWorld, input: Input) {
    expect::widget_checked(world, &[input.label()], true);
    click_ui(world, input.label());
    expect::widget_checked(world, &[input.label()], false);
}

/// The two modes of the input take a click, or they are gray.
///
/// # Example
/// `hud_settings::modes_are_enabled(world, Input::Pointer, false)`
pub(super) fn modes_are_enabled(world: &BddWorld, input: Input, enabled: bool) {
    modes_settle(world, input, [enabled; 2], |node| node.enabled);
}

/// Only this mode of the input is chosen.
///
/// # Example
/// `hud_settings::has_mode(world, Input::Pointer, CARTESIAN)`
pub(super) fn has_mode(world: &BddWorld, input: Input, mode: &str) {
    let wanted = [CARTESIAN, POLAR].map(|name| name == mode);
    modes_settle(world, input, wanted, |node| node.checked);
}

fn modes_settle(world: &BddWorld, input: Input, wanted: [bool; 2], state: fn(&A11yNode) -> bool) {
    eventually("coordinate modes", || {
        let nodes = nodes(world);
        let found = [CARTESIAN, POLAR].map(|name| mode_of(&nodes, input, name).map(state));
        let is_right = found == wanted.map(Some);
        is_right.then_some(()).ok_or_else(|| {
            format!("{input:?}: expected [Cartesian, Polar] = {wanted:?}, got {found:?}")
        })
    });
}

fn mode_button(world: &BddWorld, input: Input, mode: &str) -> A11yNode {
    eventually("coordinate mode", || {
        let found = mode_of(&nodes(world), input, mode).cloned();
        found.ok_or_else(|| format!("{input:?}: expected the radio button {mode:?}"))
    })
}

/// The two inputs have buttons with the same names: the first one below the check box is right.
fn mode_of<'a>(nodes: &'a [A11yNode], input: Input, mode: &str) -> Option<&'a A11yNode> {
    let top = |node: &A11yNode| node.center().map(|[_, y]| y);
    let check_box = nodes.iter().find(|node| node.name == input.label())?;
    let start = top(check_box)?;
    let named = nodes.iter().filter(|node| node.name == mode);
    let below = named.filter(|node| top(node).is_some_and(|y| y > start));
    below.min_by_key(|node| top(node))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, y: i16) -> A11yNode {
        let text = format!(r#"{{"name":"{name}","role":"radio button","bounds":[0,{y},20,10]}}"#);
        serde_json::from_str(&text).expect("a widget")
    }

    #[test]
    fn a_mode_belongs_to_the_check_box_above_it() {
        let nodes = [
            node("Enable Pointer Input", 0),
            node(CARTESIAN, 20),
            node(POLAR, 40),
            node("Enable Dimension Input", 60),
            node(CARTESIAN, 80),
            node(POLAR, 100),
        ];
        assert_eq!(mode_of(&nodes, Input::Pointer, POLAR), Some(&nodes[2]));
        assert_eq!(mode_of(&nodes, Input::Dimension, POLAR), Some(&nodes[5]));
        assert_eq!(mode_of(&nodes[..4], Input::Dimension, POLAR), None);
    }
}
