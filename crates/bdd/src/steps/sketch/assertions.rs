// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertions for 2D Sketch BDD steps (#4430).

use super::shared::active_sketch_index;
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{ConstraintInfo, DimensionInfo, SketchArgs, SketchEntityInfo};
use std::time::Duration;

const FOCUS_TIMEOUT: Duration = Duration::from_secs(3);

/// Query the live entities on the given 2D sketch.
pub(crate) fn sketch_entities(world: &BddWorld, sketch_index: i64) -> Vec<SketchEntityInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
}

/// Query the live constraints on the given 2D sketch.
pub(crate) fn sketch_constraints(world: &BddWorld, sketch_index: i64) -> Vec<ConstraintInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .constraints(&SketchArgs { sketch_index })
        .expect("sketch.constraints")
        .constraints
        .unwrap_or_default()
}

/// Query the live dimensions on the given 2D sketch.
pub(crate) fn sketch_dimensions(world: &BddWorld, sketch_index: i64) -> Vec<DimensionInfo> {
    world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index })
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default()
}

/// Assert the active 2D sketch is visible and contains at least `min` entities.
pub(crate) fn assert_sketch_entities(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert!(info.visible, "expected 2D sketch {sid} visible");
    let count = sketch_entities(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} entities, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` entities of wire `kind`.
pub(crate) fn assert_sketch_kind(world: &BddWorld, kind: &str, min: usize) {
    let sid = active_sketch_index(world);
    let count = sketch_entities(world, sid)
        .iter()
        .filter(|e| e.kind == kind)
        .count();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} {kind:?} entities, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` constraints.
pub(crate) fn assert_sketch_constraints(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let count = sketch_constraints(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} constraints, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` constraints matching `kind`.
pub(crate) fn assert_sketch_constraint_kind(world: &BddWorld, kind: &str, min: usize) {
    let sid = active_sketch_index(world);
    let needle = kind.to_ascii_lowercase();
    let count = sketch_constraints(world, sid)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains(&needle))
        .count();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} {kind:?} constraints, got {count}"
    );
}

/// Assert the active 2D sketch contains at least `min` dimensions.
pub(crate) fn assert_sketch_dimensions(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let count = sketch_dimensions(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} dimensions, got {count}"
    );
}

/// Assert the active 2D sketch contains a dimension whose name, expression, or kind matches `needle`.
pub(crate) fn assert_sketch_dimension_text(world: &BddWorld, needle: &str) {
    let sid = active_sketch_index(world);
    let list = sketch_dimensions(world, sid);
    let matched = list.iter().any(|d| {
        d.name.contains(needle) || d.expression.contains(needle) || d.kind.contains(needle)
    });
    assert!(
        matched,
        "2D sketch {sid}: expected dimension matching {needle:?}, got {list:?}"
    );
}

/// Assert the active 2D sketch is open for editing and contains at least `min` entities.
pub(crate) fn assert_sketch_editing(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert!(info.editing, "expected 2D sketch {sid} active for editing");
    let count = sketch_entities(world, sid).len();
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} entities, got {count}"
    );
}

/// Assert the active 2D sketch is no longer in edit mode.
pub(crate) fn assert_sketch_not_editing(world: &BddWorld) {
    let sid = active_sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index: sid })
        .expect("sketch.get");
    assert!(!info.editing, "expected 2D sketch {sid} to exit edit mode");
}

/// Assert no object is selected while the active 2D sketch still holds `min` entities.
pub(crate) fn assert_sketch_unselected(world: &BddWorld, min: usize) {
    expect::selected(world, 0);
    assert_sketch_entities(world, min);
}

/// Assert exactly `count` objects are selected and no context menu is open.
pub(crate) fn assert_sketch_selected_menu_closed(world: &BddWorld, count: i64) {
    expect::menu_open(world, false);
    expect::selected(world, count);
}

/// Assert at least `min` objects are currently selected.
pub(crate) fn assert_sketch_selected_min(world: &BddWorld, min: i64) {
    let client = world.client().expect("wire client");
    let count = client.model().selection().expect("model.selection").count;
    assert!(
        count >= min,
        "expected at least {min} selected objects, got {count}"
    );
}

/// Assert a 2D sketch interactive tool or command is currently active (not Ready).
pub(crate) fn assert_sketch_tool_active(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let state = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text").text;
    let running = !state.active_command.is_empty()
        || !state.active_tool.is_empty()
        || (!status.is_empty() && !status.eq_ignore_ascii_case("Ready"));
    assert!(
        running,
        "expected an active 2D sketch tool, got state={state:?} status={status:?}"
    );
}

/// Assert no 2D sketch command is currently running and the host is idle.
pub(crate) fn assert_sketch_tool_idle(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let state = client.interaction().state().expect("interaction.state");
    assert!(
        !state.busy && state.active_command.is_empty(),
        "expected idle 2D sketch host, got state={state:?}"
    );
}

/// Assert the accessible input control named `label` currently has keyboard focus.
pub(crate) fn assert_sketch_field_focused(world: &BddWorld, label: &str) {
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

/// Assert the document holds at least `min` sketch block definitions.
pub(crate) fn assert_sketch_blocks(world: &BddWorld, min: usize) {
    let count = world
        .client()
        .expect("wire client")
        .sketch()
        .block_definitions()
        .expect("sketch.blockDefinitions")
        .definitions
        .as_deref()
        .map_or(0, <[_]>::len);
    assert!(
        count >= min,
        "expected at least {min} sketch block definitions, got {count}"
    );
}

/// Assert the active sketch holds at least `min` sketch block instances.
pub(crate) fn assert_sketch_block_instances(world: &BddWorld, min: usize) {
    let sid = active_sketch_index(world);
    let count = world
        .client()
        .expect("wire client")
        .sketch()
        .block_instances(&SketchArgs { sketch_index: sid })
        .expect("sketch.blockInstances")
        .instances
        .as_deref()
        .map_or(0, <[_]>::len);
    assert!(
        count >= min,
        "2D sketch {sid}: expected at least {min} block instances, got {count}"
    );
}

/// Assert the active document contains at least `min` 2D sketches.
pub(crate) fn assert_sketch_count(world: &BddWorld, min: usize) {
    let count = world
        .client()
        .expect("wire client")
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .as_deref()
        .map_or(0, <[_]>::len);
    assert!(
        count >= min,
        "expected at least {min} 2D sketches, got {count}"
    );
}

/// Assert the active sketch format modes match the specified optional flags.
pub(crate) fn assert_sketch_format(
    world: &BddWorld,
    construction: Option<bool>,
    centerline: Option<bool>,
    driven: Option<bool>,
) {
    let modes = world
        .client()
        .expect("wire client")
        .sketch()
        .format_modes()
        .expect("sketch.formatModes")
        .modes;
    if let Some(exp) = construction {
        assert_eq!(modes.construction, exp, "construction format mode");
    }
    if let Some(exp) = centerline {
        assert_eq!(modes.centerline, exp, "centerline format mode");
    }
    if let Some(exp) = driven {
        assert_eq!(modes.driven_dimension, exp, "driven dimension format mode");
    }
}

/// Assert the active sketch inference options match the specified optional flags.
pub(crate) fn assert_sketch_inference(
    world: &BddWorld,
    infer: Option<bool>,
    constrain: Option<bool>,
) {
    let opts = world
        .client()
        .expect("wire client")
        .sketch()
        .inference_options()
        .expect("sketch.inferenceOptions");
    if let Some(exp) = infer {
        assert_eq!(opts.infer_enabled, exp, "sketch infer_enabled");
    }
    if let Some(exp) = constrain {
        assert_eq!(opts.constrain_enabled, exp, "sketch constrain_enabled");
    }
}

/// Assert the transaction undo/redo flags match the specified optional expectations.
pub(crate) fn assert_sketch_undo_state(
    world: &BddWorld,
    can_undo: Option<bool>,
    can_redo: Option<bool>,
) {
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    if let Some(exp) = can_undo {
        assert_eq!(state.can_undo, exp, "transactions can_undo");
    }
    if let Some(exp) = can_redo {
        assert_eq!(state.can_redo, exp, "transactions can_redo");
    }
}
