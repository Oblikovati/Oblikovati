// SPDX-License-Identifier: GPL-2.0-only
//! The options of a list in a captured panel. Only an open list shows them (#4405).

use super::{
    captured_panel::{PANEL_OPENS, named},
    shared::send_key,
};
use crate::{a11y::A11yNode, steps::shell::live_controls::nodes, wait::wait_for, world::BddWorld};

/// The options that the open list `name` does not have.
///
/// # Example
/// `missing_options(world, &nodes(world), "Type", &["Solid".into()]).is_none()`
pub(super) fn missing_options(
    world: &mut BddWorld,
    shown: &[A11yNode],
    name: &str,
    options: &[String],
) -> Option<String> {
    let absent = |nodes: &[A11yNode]| -> Vec<String> {
        let is_absent = |option: &&String| named(nodes, option).is_none();
        options.iter().filter(is_absent).cloned().collect()
    };
    if options.len() < 2 || absent(shown).is_empty() {
        return None;
    }
    if let Err(cause) = world.click_widget(name) {
        return Some(format!("{name:?}: the list does not open: {cause}"));
    }
    // The list shows its options some frames after the click.
    let is_open = || absent(&nodes(world)).is_empty().then_some(());
    let missing = match wait_for(PANEL_OPENS, is_open) {
        Some(()) => Vec::new(),
        None => absent(&nodes(world)),
    };
    send_key(world, "Escape");
    (!missing.is_empty()).then(|| format!("{name:?}: the list has no {missing:?}"))
}
