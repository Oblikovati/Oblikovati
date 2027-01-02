// SPDX-License-Identifier: GPL-2.0-only
//! The constraint glyphs that the window shows in a 3D sketch, read and clicked in the window (#4431).

use crate::{wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch3d::marks::{
    MARK_TIME, are_shown, click, glyphs, place, selection_is,
};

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
