// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch format & text steps (#4306).

use crate::world::BddWorld;
use oblikovati_api::wire::SketchArgs;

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
