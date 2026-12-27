// SPDX-License-Identifier: GPL-2.0-only
//! The constraint glyphs that the window shows in a 3D sketch, read and clicked in the window (#4431).

use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
use std::time::Duration;

const MARK_TIME: Duration = Duration::from_secs(3);

/// The glyphs in the order of the relations, such as "Parallel to X Axis constraint".
///
/// # Example
/// `marks::glyphs(world).len()`
pub(super) fn glyphs(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("accessible widgets");
    let is_glyph = |node: &A11yNode| node.role == "button" && node.name.ends_with(" constraint");
    nodes.into_iter().filter(is_glyph).collect()
}

/// The window shows glyphs, or it shows none.
///
/// # Example
/// `marks::are_shown(world, true)`
pub(super) fn are_shown(world: &BddWorld, shown: bool) {
    let settled = wait_for(MARK_TIME, || {
        (glyphs(world).is_empty() != shown).then_some(())
    });
    let found = glyphs(world);
    assert!(
        settled.is_some(),
        "glyphs: expected shown = {shown}, got {found:?}"
    );
}

/// The window shows a glyph of the relation `name`, or it shows none.
///
/// # Example
/// `marks::is_shown(world, "Fix", true)`
pub(super) fn is_shown(world: &BddWorld, name: &str, shown: bool) {
    let wanted = format!("{name} constraint");
    let has = || glyphs(world).iter().any(|glyph| glyph.name == wanted);
    let settled = wait_for(MARK_TIME, || (has() == shown).then_some(()));
    let found = glyphs(world);
    assert!(
        settled.is_some(),
        "{wanted:?}: expected shown = {shown}, got {found:?}"
    );
}

/// The window shows `count` glyphs.
///
/// # Example
/// `marks::count_is(world, 2)`
pub(super) fn count_is(world: &BddWorld, count: usize) {
    let settled = wait_for(MARK_TIME, || (glyphs(world).len() == count).then_some(()));
    let found = glyphs(world);
    assert!(settled.is_some(), "glyphs: expected {count}, got {found:?}");
}

/// The state of selection of each glyph, in the order of the relations.
///
/// # Example
/// `marks::selection_is(world, &[true, false])`
pub(super) fn selection_is(world: &BddWorld, wanted: &[bool]) {
    let states = || -> Vec<bool> { glyphs(world).iter().map(|glyph| glyph.checked).collect() };
    let settled = wait_for(MARK_TIME, || (states() == wanted).then_some(()));
    let found = glyphs(world);
    assert!(
        settled.is_some(),
        "selected glyphs: expected {wanted:?}, got {found:?}"
    );
}

/// Click the glyph `index` with the mouse.
///
/// # Example
/// `marks::click(world, 0)`
pub(super) fn click(world: &mut BddWorld, index: usize) {
    let at = place(world, index);
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|error| panic!("click glyph {index}: {error}"));
}

/// The middle of the glyph `index`, for a click.
///
/// # Example
/// `let at = marks::place(world, 0);`
pub(super) fn place(world: &BddWorld, index: usize) -> [i16; 2] {
    let found = wait_for(MARK_TIME, || glyphs(world).get(index)?.center());
    found.unwrap_or_else(|| panic!("glyph {index}: expected it, got {:?}", glyphs(world)))
}
