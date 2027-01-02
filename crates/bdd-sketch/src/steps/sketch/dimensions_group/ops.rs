// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch dimension steps (#4306).

use crate::world::BddWorld;
use oblikovati_api::{
    types::OVER_CONSTRAINED_PROMPT,
    wire::{GetSketchSettingsArgs, SetSketchSettingsArgs, SketchArgs},
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

/// Set the document to ask before a dimension over-constrains the sketch.
///
/// # Example
/// `warn_of_over_constraint(world)`
pub(in crate::steps::sketch) fn warn_of_over_constraint(world: &BddWorld) {
    let client = world.client().expect("wire client");
    // The document 0 is the active one.
    let read = client
        .documents()
        .get_sketch_settings(&GetSketchSettingsArgs::default());
    let mut settings = read.expect("document.getSketchSettings").settings;
    settings.over_constrained_behavior = OVER_CONSTRAINED_PROMPT;
    let request = SetSketchSettingsArgs {
        settings,
        ..Default::default()
    };
    let set = client.documents().set_sketch_settings(&request);
    set.expect("document.setSketchSettings");
}

/// # Example
/// `fetch_active_dimensions(world).len()`
pub(in crate::steps::sketch) fn fetch_active_dimensions(
    world: &BddWorld,
) -> Vec<oblikovati_api::wire::DimensionInfo> {
    let args = SketchArgs {
        sketch_index: active_sketch_index(world),
    };
    world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&args)
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default()
}
