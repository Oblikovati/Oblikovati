// SPDX-License-Identifier: GPL-2.0-only
//! Wait for the window to show the result of an input.

use crate::{
    a11y::{A11yNode, collect_accessible_text},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

/// The time in which the window shows the result of an input.
const SETTLE_TIME: Duration = Duration::from_secs(2);

/// Assert that `needle` appears (case-insensitively) in the live accessible UI text.
pub(super) fn assert_text_visible(world: &BddWorld, needle: &str) {
    let lowered = needle.to_ascii_lowercase();
    let shown = |nodes: &[A11yNode]| {
        let text = collect_accessible_text(nodes).to_ascii_lowercase();
        text.contains(&lowered).then_some(())
    };
    wait_for_widgets(
        world,
        &format!("visible UI text containing {needle:?}"),
        shown,
    );
}

/// Read the widgets until `found` gives a value. The window shows the result of an input one or
/// more frames after the input, thus one read is not sufficient.
pub(super) fn wait_for_widgets<T>(
    world: &BddWorld,
    expected: &str,
    found: impl Fn(&[A11yNode]) -> Option<T>,
) -> T {
    let mut nodes = Vec::new();
    let value = wait_for(SETTLE_TIME, || {
        nodes = world.query_widgets().expect("query AccessKit widgets");
        found(&nodes)
    });
    value.unwrap_or_else(|| {
        let text = collect_accessible_text(&nodes);
        panic!("expected {expected}, got: {text:?}")
    })
}
