// SPDX-License-Identifier: GPL-2.0-only
//! OK and Apply of an open panel, and the buttons of the tools that do the same as OK. The
//! design documents of the scenarios tell their state: they are disabled until each required
//! selection is made (INTEGRATION.md of the area, and scenario
//! common-class-a-surface-tool-23). A captured list of buttons does not repeat this (#4405).

use crate::a11y::A11yNode;

/// The names of the buttons that accept a panel, in each panel.
pub(super) const ACCEPTS: [&str; 2] = ["OK", "Apply"];
/// The buttons of the mesh tools and of Shell Stitch that do the same as OK. The other panels do not
/// have them.
const TOOL_ACCEPTS: [&str; 8] = [
    "Fill All", "Reduce", "Smooth", "Build", "Subset", "Delete", "Go", "Stitch",
];

/// Whether `name` is a button that accepts the panel.
///
/// # Example
/// `assert!(accepts_panel("OK") && !accepts_panel("Reset"));`
pub(super) fn accepts_panel(name: &str) -> bool {
    TOOL_ACCEPTS.contains(&name) || ACCEPTS.contains(&name)
}

/// The selection that the open panel still needs, as the panel tells it, or nothing.
///
/// # Example
/// `let button_is_enabled = missing_selection(&nodes(world)).is_none();`
pub(super) fn missing_selection(shown: &[A11yNode]) -> Option<&str> {
    let is_missing = |node: &&A11yNode| asks_for_selection(&node.name) || is_short(&node.value);
    shown.iter().find(is_missing).map(|node| node.name.as_str())
}

/// The hint below the fields, such as `curves: expected at least 1 selection(s) (got "0")`. A field
/// with a maximum shows only "0/1", also when it is optional, thus its value does not tell this.
fn asks_for_selection(text: &str) -> bool {
    let wanted = text.split_once(": expected at least ");
    wanted.is_some_and(|(_, rest)| rest.contains(" selection(s)"))
}

/// "0 (min 1)" is the value of a selection field without a maximum.
fn is_short(value: &str) -> bool {
    let counts = value.trim_end_matches(')').split_once(" (min ");
    let counts = counts.and_then(|(made, least)| Some((count(made)?, count(least)?)));
    counts.is_some_and(|(made, least)| made < least)
}

fn count(text: &str) -> Option<usize> {
    text.trim().parse().ok()
}

#[cfg(test)]
#[path = "accept_buttons_tests.rs"]
mod tests;
