// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the active sketch: its solver count, its entities, its glyphs, and the selection.

use super::SETTLE_TIME;
use crate::{steps::sketch::active_sketch_index, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{ConstraintGlyphsVisibilityArgs, SketchArgs};

/// Wait until `read` gives `expected`; then fail with the last value.
fn settles_at<T: PartialEq + std::fmt::Debug>(what: &str, expected: T, read: impl Fn() -> T) {
    let mut last = None;
    let settled = wait_for(SETTLE_TIME, || {
        let value = read();
        let reached = value == expected;
        last = Some(value);
        reached.then_some(())
    });
    assert!(
        settled.is_some(),
        "{what}: expected {expected:?}, got {last:?}"
    );
}

/// The solver of the active sketch needs `count` more dimensions.
///
/// # Example
/// `expect::dimensions_needed(world, 4)`
pub(crate) fn dimensions_needed(world: &BddWorld, count: i64) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    settles_at("dimensions needed", count, || {
        let status = client
            .sketch()
            .constraint_status(&SketchArgs { sketch_index });
        status.expect("sketch.constraintStatus").dof
    });
}

/// The active sketch gets at least `minimum` entities of the wire kind `kind`: a click commits its
/// curve in a later frame.
///
/// # Example
/// `expect::sketch_has(world, "circle", 2)`
pub(crate) fn sketch_has(world: &BddWorld, kind: &str, minimum: usize) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let mut count = 0;
    let reached = wait_for(SETTLE_TIME, || {
        let listed = client.sketch().entities(&SketchArgs { sketch_index });
        let entities = listed.expect("sketch.entities").entities;
        let entities = entities.unwrap_or_default();
        count = entities.iter().filter(|e| e.kind == kind).count();
        (count >= minimum).then_some(())
    });
    assert!(
        reached.is_some(),
        "sketch {sketch_index}: expected at least {minimum} of {kind:?}, got {count}"
    );
}

/// The constraint glyphs of the active sketch have the visibility `shown`.
///
/// # Example
/// `expect::constraint_glyphs(world, false)`
pub(crate) fn constraint_glyphs(world: &BddWorld, shown: bool) {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    settles_at("constraint glyphs shown", shown, || {
        let args = ConstraintGlyphsVisibilityArgs { sketch_index };
        let visibility = client.constrain().glyph_visibility(&args);
        visibility.expect("constrain.glyphVisibility").shown
    });
}

/// The selection has exactly `count` objects.
///
/// # Example
/// `expect::selected(world, 1)`
pub(crate) fn selected(world: &BddWorld, count: i64) {
    let client = world.client().expect("wire client");
    settles_at("selected objects", count, || {
        client.model().selection().expect("model.selection").count
    });
}
