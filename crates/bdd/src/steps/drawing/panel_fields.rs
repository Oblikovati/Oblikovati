// SPDX-License-Identifier: GPL-2.0-only
//! The choice of an option in the list of a tool panel, with the mouse (#4434).

use super::helpers::wait_for_widget;
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const OPENING_TIME: Duration = Duration::from_secs(3);

/// Open the list of the field and click one of its options.
pub(crate) fn choose_option(world: &mut BddWorld, label: &str, option: &str) {
    open_options(world, label);
    click_row(world, option);
    expect::field_value(world, label, option);
}

/// Open the list of the field.
pub(crate) fn open_options(world: &mut BddWorld, label: &str) {
    let _ = wait_for_widget(world, label);
    click_row(world, label);
}

fn click_row(world: &mut BddWorld, name: &str) {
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
