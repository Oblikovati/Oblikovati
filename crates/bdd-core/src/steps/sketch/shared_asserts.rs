// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated black-box wire and AccessKit assertions shared across all
//! 9 2D Sketch BDD step groups (#4306).

use crate::steps::sketch::shared::active_sketch_index;
use crate::world::BddWorld;
use oblikovati_api::wire::{SketchArgs, SketchEntityInfo};

/// Every entity `sketch.entities` reports for the active sketch.
pub fn active_sketch_entities(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let idx = active_sketch_index(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
}

/// `[x, y]` points (cm) an entity reports, skipping malformed rows.
pub fn entity_points_cm(entity: &SketchEntityInfo) -> Vec<[f64; 2]> {
    entity
        .points
        .iter()
        .flatten()
        .flatten()
        .filter(|p| p.len() >= 2)
        .map(|p| [p[0], p[1]])
        .collect()
}

pub fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
