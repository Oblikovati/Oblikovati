// SPDX-License-Identifier: GPL-2.0-only
//! The fields of a sketch panel and the rows of the Model Browser (#4430).

use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// The fields show three decimals.
const SAME: f64 = 5.0e-4; // tol:test

/// The field `label` shows the number `wanted`, in its own unit.
///
/// # Example
/// `panel_checks::number_is(world, "Count", 5.0)`
pub(super) fn number_is(world: &BddWorld, label: &str, wanted: f64) {
    let found = world.find_widget(label);
    found.unwrap_or_else(|cause| panic!("field {label:?}: {cause}"));
    let mut shown = f64::NAN;
    let settled = wait_for(SETTLE_TIME, || {
        shown = expect::number_in_field(world, label);
        ((shown - wanted).abs() < SAME).then_some(())
    });
    assert!(
        settled.is_some(),
        "field {label:?}: expected {wanted}, got {shown}"
    );
}

/// A row of the Model Browser has `part` in its name, or no row has it.
///
/// # Example
/// `panel_checks::browser_has(world, "Circular Pattern", true)`
pub(super) fn browser_has(world: &BddWorld, part: &str, shown: bool) {
    let rows = || -> Vec<String> {
        let nodes = world.query_widgets().unwrap_or_default().into_iter();
        let rows = nodes.filter(|node| node.role == "tree item" && node.bounds.is_some());
        rows.map(|node| node.name).collect()
    };
    let has_it = || rows().iter().any(|name| name.contains(part));
    let settled = wait_for(SETTLE_TIME, || (has_it() == shown).then_some(()));
    assert!(
        settled.is_some(),
        "browser row with {part:?}: expected shown = {shown}, got {:?}",
        rows()
    );
}
