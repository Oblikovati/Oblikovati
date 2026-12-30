// SPDX-License-Identifier: GPL-2.0-only
//! Live Part viewport coordinate input and checked-state AccessKit assertions (#4305).

use crate::world::BddWorld;
pub(crate) use oblikovati_bdd_core::steps::part::part_viewport::part_viewport_center;

/// Click the live Part viewport centre, where the Home view centres the solid.
pub(crate) fn click_part_viewport_center(world: &mut BddWorld) {
    let pt = part_viewport_center(world);
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click Part viewport at {pt:?} failed: {e}"));
}

/// Assert a radio/toggle widget exists and AccessKit reports it checked.
pub(in crate::steps::part) fn assert_widget_checked(world: &BddWorld, label: &str) {
    let node = world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("expected checked widget {label:?}: {e}"));
    assert!(
        node.checked,
        "expected widget {label:?} to be checked, got {node:?}"
    );
}
