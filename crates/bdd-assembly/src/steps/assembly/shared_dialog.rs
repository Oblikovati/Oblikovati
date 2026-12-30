// SPDX-License-Identifier: GPL-2.0-only
//! Assembly behavior of generic dialog steps whose step text the drawing area also uses
//! ("I choose OK", "I choose Cancel", "I acknowledge the warning/message"). Cucumber binds
//! one function per step text, so the drawing binding delegates here when the active
//! document is not a drawing (#4302).

use super::helpers::click_widget_live;
use crate::world::BddWorld;

/// Returns whether a ribbon button named `command` is currently visible in the accessibility tree.
pub(crate) fn ribbon_button_visible(world: &BddWorld, command: &str) -> bool {
    world.query_widgets().is_ok_and(|nodes| {
        nodes
            .iter()
            .any(|node| node.role == "button" && node.name == command && node.center().is_some())
    })
}

/// Expands a collapsed ribbon group popup (`group`) when `command` is not directly visible in the
/// ribbon, returning `true` when the popup was opened.
pub(crate) fn open_ribbon_group_if_collapsed(
    world: &mut BddWorld,
    command: &str,
    group: &str,
) -> bool {
    if ribbon_button_visible(world, command) {
        return false;
    }
    click_widget_live(world, group);
    true
}
