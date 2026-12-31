// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch format & text steps (#4306).

use crate::world::BddWorld;
use oblikovati_api::{
    types::SketchFormatModes,
    wire::{AddConstraintArgs, SketchArgs, SketchFormatModesView},
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

/// The dimensions of the active sketch.
///
/// # Example
/// `fetch_dimensions(world)[0].linear_diameter`
pub(super) fn fetch_dimensions(world: &BddWorld) -> Vec<oblikovati_api::wire::DimensionInfo> {
    let args = SketchArgs {
        sketch_index: active_sketch_index(world),
    };
    let client = world.client().expect("wire client");
    let listed = client.sketch().dimensions(&args);
    listed
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default()
}

pub(super) fn set_format_mode(
    world: &mut BddWorld,
    construction: Option<bool>,
    centerline: Option<bool>,
    driven: Option<bool>,
) {
    ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let current = client
        .sketch()
        .format_modes()
        .expect("sketch.formatModes")
        .modes;
    let view = merge_format_modes(current, construction, centerline, driven);
    client
        .sketch()
        .set_format_modes(&view)
        .expect("sketch.setFormatModes");
}

fn merge_format_modes(
    mut modes: SketchFormatModes,
    construction: Option<bool>,
    centerline: Option<bool>,
    driven: Option<bool>,
) -> SketchFormatModesView {
    modes.construction = construction.unwrap_or(modes.construction);
    modes.centerline = centerline.unwrap_or(modes.centerline);
    modes.driven_dimension = driven.unwrap_or(modes.driven_dimension);
    SketchFormatModesView { modes }
}

/// Add a `parallel` constraint between the first and third non-construction lines of the active
/// sketch (the opposite horizontal sides of a seeded rectangle) if none exists yet.
pub(super) fn ensure_rectangle_parallel_constraint(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    let line_ids: Vec<u64> = active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line" && !e.construction)
        .map(|e| e.id)
        .collect();
    if line_ids.len() >= 3 {
        let _ = world
            .client()
            .expect("wire client")
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: idx,
                kind: "parallel".into(),
                entities: Some(vec![line_ids[0], line_ids[2]]),
                ..Default::default()
            });
    }
}
