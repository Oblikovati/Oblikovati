// SPDX-License-Identifier: GPL-2.0-only
//! What a user does to group surfaces and curves, and what the Model Browser then shows (#4405).

use super::collections::{add_flat_patch, body_keys};
use crate::{
    steps::advanced_surfacing::{
        shared::start_named_tool,
        tool_windows::fill_tool,
        tree_rows::{assert_children, assert_no_row},
    },
    world::BddWorld,
};
use oblikovati_api::wire::SelectArgs;

/// Pick the full bodies of the features `names` in this order.
///
/// # Example
/// `pick_bodies(world, &["k1", "k2"]);`
pub(crate) fn pick_bodies(world: &BddWorld, names: &[&str]) {
    let args = SelectArgs {
        refs: Some(body_keys(world, names)),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args);
    picked.unwrap_or_else(|e| panic!("model.select({args:?}): {e}"));
}

/// Group the bodies of `members` with the Group tool.
///
/// # Example
/// `group_bodies(world, "grp2", &["k1", "k2"]);`
pub(crate) fn group_bodies(world: &mut BddWorld, group: &str, members: &[&str]) {
    pick_bodies(world, members);
    group_picked(world, group, members);
}

/// Group the picked bodies, which are `members`.
///
/// # Example
/// `group_picked(world, "Group1", &["PickedSrf1", "PickedSrf2"]);`
pub(crate) fn group_picked(world: &mut BddWorld, group: &str, members: &[&str]) {
    fill_tool(world, "Group", &[("Name", group)]);
    assert_children(world, group, members);
}

/// Make one flat surface for each name, side by side, and group them.
///
/// # Example
/// `create_group_of_panels(world, "Group1", &["Left", "Right"]);`
pub(crate) fn create_group_of_panels(world: &mut BddWorld, group: &str, panels: &[&str]) {
    for (index, panel) in panels.iter().enumerate() {
        let start = 15.0 * index as f64;
        add_flat_patch(world, panel, [start, start + 10.0], [0.0, 10.0]);
    }
    group_bodies(world, group, panels);
}

/// Pick the member `member` and remove its group `group`.
///
/// # Example
/// `ungroup(world, "Group1", "Left");`
pub(crate) fn ungroup(world: &mut BddWorld, group: &str, member: &str) {
    pick_bodies(world, &[member]);
    start_named_tool(world, "Ungroup");
    assert_no_row(world, group);
}
