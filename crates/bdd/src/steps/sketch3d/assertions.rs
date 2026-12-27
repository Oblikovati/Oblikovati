// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertions for 3D Sketch BDD steps (#4431).

use super::{
    marks,
    shared_live::{active_sketch3d_index, sketch3d_entities, status_text},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{Constraint3DInfo, Dimension3DInfo, Sketch3DArgs};
use std::time::Duration;

const FOCUS_TIMEOUT: Duration = Duration::from_secs(3);

/// Query the live 3D constraints on the active 3D sketch.
pub(crate) fn sketch3d_constraints(world: &BddWorld, sketch_index: i64) -> Vec<Constraint3DInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default()
}

/// Query the live 3D dimensions on the active 3D sketch.
pub(crate) fn sketch3d_dimensions(world: &BddWorld, sketch_index: i64) -> Vec<Dimension3DInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .dimensions(&Sketch3DArgs { sketch_index })
        .expect("sketch3d.dimensions")
        .dimensions
        .unwrap_or_default()
}

/// Assert the active 3D sketch is visible and contains at least `min` entities.
pub(crate) fn assert_sketch3d_entities(world: &BddWorld, min: usize) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.visible, "expected 3D sketch {sid} visible");
    let count = sketch3d_entities(world, sid).len();
    assert!(
        count >= min,
        "3D sketch {sid}: expected at least {min} entities, got {count}"
    );
}

/// Assert the active 3D sketch contains at least `min` entities of wire `kind`.
pub(crate) fn assert_sketch3d_kind(world: &BddWorld, kind: &str, min: usize) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid)
        .iter()
        .filter(|e| e.kind == kind)
        .count();
    assert!(
        count >= min,
        "3D sketch {sid}: expected at least {min} {kind:?} entities, got {count}"
    );
}

/// Assert the active 3D sketch contains at least `min` constraints.
pub(crate) fn assert_sketch3d_constraints(world: &BddWorld, min: usize) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_constraints(world, sid).len();
    assert!(
        count >= min,
        "3D sketch {sid}: expected at least {min} constraints, got {count}"
    );
}

/// Assert the active 3D sketch contains at least `min` dimensions.
pub(crate) fn assert_sketch3d_dimensions(world: &BddWorld, min: usize) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_dimensions(world, sid).len();
    assert!(
        count >= min,
        "3D sketch {sid}: expected at least {min} dimensions, got {count}"
    );
}

/// Assert the active 3D sketch is open for editing and contains at least `min` entities.
pub(crate) fn assert_editing_with_entities(world: &BddWorld, min: usize) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.editing, "expected 3D sketch {sid} active for editing");
    let count = sketch3d_entities(world, sid).len();
    assert!(
        count >= min,
        "3D sketch {sid}: expected at least {min} entities, got {count}"
    );
}

/// Assert no object is selected while the active 3D sketch still holds `min` entities.
pub(crate) fn assert_unselected_entities(world: &BddWorld, min: usize) {
    expect::selected(world, 0);
    assert_sketch3d_entities(world, min);
}

/// Assert exactly `count` objects are selected and no context menu is open.
pub(crate) fn assert_selected_menu_closed(world: &BddWorld, count: i64) {
    expect::menu_open(world, false);
    expect::selected(world, count);
}

/// Assert at least one 3D sketch constraint glyph is currently selected.
pub(crate) fn assert_any_glyph_selected(world: &BddWorld) {
    let settled = wait_for(FOCUS_TIMEOUT, || {
        marks::glyphs(world).iter().any(|g| g.checked).then_some(())
    });
    assert!(
        settled.is_some(),
        "expected a selected constraint glyph, got {:?}",
        marks::glyphs(world)
    );
}

/// Assert no visible 3D sketch constraint glyph is currently selected.
pub(crate) fn assert_no_glyph_selected(world: &BddWorld) {
    let settled = wait_for(FOCUS_TIMEOUT, || {
        marks::glyphs(world)
            .iter()
            .all(|g| !g.checked)
            .then_some(())
    });
    assert!(
        settled.is_some(),
        "expected no selected constraint glyph, got {:?}",
        marks::glyphs(world)
    );
}

/// Assert the accessible input control named `label` currently has keyboard focus.
pub(crate) fn assert_field_focused(world: &BddWorld, label: &str) {
    let settled = wait_for(FOCUS_TIMEOUT, || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .iter()
            .any(|n| n.name.eq_ignore_ascii_case(label) && n.focused)
            .then_some(())
    });
    assert!(
        settled.is_some(),
        "expected input field {label:?} to have keyboard focus"
    );
}

/// Assert a 3D sketch interactive tool or command is currently active (not Ready).
pub(crate) fn assert_sketch3d_tool_active(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let state = client.interaction().state().expect("interaction.state");
    let status = status_text(world);
    let running = !state.active_command.is_empty()
        || !state.active_tool.is_empty()
        || (!status.is_empty() && !status.eq_ignore_ascii_case("Ready"));
    assert!(
        running,
        "expected an active 3D sketch tool, got state={state:?} status={status:?}"
    );
}
