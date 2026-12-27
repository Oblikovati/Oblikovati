// SPDX-License-Identifier: GPL-2.0-only
//! Wait for the window to show the result of an input.

use crate::{
    a11y::{A11yNode, collect_accessible_text},
    world::BddWorld,
};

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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        if let Some(value) = found(&nodes) {
            return value;
        }
        let text = collect_accessible_text(&nodes);
        assert!(
            std::time::Instant::now() < deadline,
            "expected {expected}, got: {text:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}
