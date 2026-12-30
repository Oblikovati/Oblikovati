// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch dimension steps (#4306).

use crate::{mm_point, world::BddWorld};
use oblikovati_api::{
    types::OVER_CONSTRAINED_PROMPT,
    wire::{
        AddDimensionArgs, AddSketchEntityArgs, GetSketchSettingsArgs, SetSketchSettingsArgs,
        SketchArgs,
    },
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn add_dimension(
    world: &mut BddWorld,
    kind: &str,
    orientation: &str,
    expression: &str,
    driven: bool,
) {
    let idx = ensure_active_sketch(world);
    let entities = Some(resolve_dimension_targets(world, idx, kind));
    let args = build_add_dimension_args(idx, kind, orientation, expression, driven, entities);
    world
        .client()
        .expect("wire client")
        .dimension()
        .add(&args)
        .unwrap_or_else(|e| panic!("dimension.add({kind}) failed: {e}"));
}

fn resolve_dimension_targets(world: &mut BddWorld, idx: i64, kind: &str) -> Vec<u64> {
    let entities = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    match kind {
        "radius" | "diameter" => {
            if let Some(id) = entities
                .iter()
                .rev()
                .find(|e| matches!(e.kind.as_str(), "circle" | "arc"))
                .map(|e| e.id)
            {
                return vec![id];
            }
            vec![seed_dimension_circle(world, idx)]
        }
        "angle" => {
            let mut lines: Vec<u64> = entities
                .iter()
                .filter(|e| e.kind == "line")
                .map(|e| e.id)
                .collect();
            while lines.len() < 2 {
                let offset = lines.len() as f64 * 5.0;
                lines.push(seed_line(world, [offset, 0.0], [offset + 4.0, 2.0]));
            }
            lines[lines.len() - 2..].to_vec()
        }
        _ => {
            if let Some(id) = entities
                .iter()
                .rev()
                .find(|e| e.kind == "line")
                .map(|e| e.id)
            {
                return vec![id];
            }
            vec![seed_line(world, [0.0, 0.0], [20.0, 0.0])]
        }
    }
}

fn seed_dimension_circle(world: &mut BddWorld, idx: i64) -> u64 {
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: idx,
            kind: "circle".into(),
            points: Some(vec![mm_point([10.0, 10.0])]),
            radius: "5 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
    world.sketch.entity_count += 1;
    reply.entity_id
}

fn build_add_dimension_args(
    sketch_index: i64,
    kind: &str,
    orientation: &str,
    expression: &str,
    driven: bool,
    entities: Option<Vec<u64>>,
) -> AddDimensionArgs {
    AddDimensionArgs {
        sketch_index,
        kind: kind.into(),
        entities,
        expression: expression.into(),
        orientation: orientation.into(),
        driven,
        ..Default::default()
    }
}

/// Set the document to ask before a dimension over-constrains the sketch.
///
/// # Example
/// `warn_of_over_constraint(world)`
pub(super) fn warn_of_over_constraint(world: &BddWorld) {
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

pub(super) fn auto_dimension(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .auto_dimension(&SketchArgs { sketch_index: idx })
        .expect("sketch.autoDimension");
}

pub(super) fn assert_dimensions_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let dims = world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index: idx })
        .expect("sketch.dimensions");
    let count = dims.dimensions.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected at least one sketch dimension");
}

pub(super) fn assert_dimension_matches(world: &BddWorld, needle: &str) {
    let idx = active_sketch_index(world);
    let dims = world
        .client()
        .expect("wire client")
        .sketch()
        .dimensions(&SketchArgs { sketch_index: idx })
        .expect("sketch.dimensions");
    let list = dims.dimensions.unwrap_or_default();
    let matched = list.iter().any(|d| {
        d.name.contains(needle) || d.expression.contains(needle) || d.kind.contains(needle)
    });
    assert!(
        matched,
        "expected dimension matching {needle:?}, got {list:?}"
    );
}

/// # Example
/// `fetch_active_dimensions(world).len()`
pub(super) fn fetch_active_dimensions(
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
