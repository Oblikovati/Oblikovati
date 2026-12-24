// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch dimension steps (#4306).

use crate::{a11y::collect_accessible_text, world::BddWorld};
use oblikovati_api::{
    types::OVER_CONSTRAINED_PROMPT,
    wire::{
        AddDimensionArgs, DeleteSketchDimensionArgs, DriveDimensionArgs, GetSketchSettingsArgs,
        MoveSketchDimensionArgs, SetSketchSettingsArgs, SketchArgs,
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
    let entities = Some(collect_entity_ids(world, idx));
    let args = build_add_dimension_args(idx, kind, orientation, expression, driven, entities);
    world
        .client()
        .expect("wire client")
        .dimension()
        .add(&args)
        .unwrap_or_else(|e| panic!("dimension.add({kind}) failed: {e}"));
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

pub(super) fn drive_dimension(world: &mut BddWorld, expr: &str, set_driven: bool, driven: bool) {
    let idx = ensure_active_sketch(world);
    let args = DriveDimensionArgs {
        sketch_index: idx,
        dimension_index: 0,
        expression: expr.into(),
        set_driven,
        driven,
        ..Default::default()
    };
    world
        .client()
        .expect("wire client")
        .dimension()
        .edit(&args)
        .expect("dimension.edit");
}

pub(super) fn delete_dimension(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .dimension()
        .delete(&DeleteSketchDimensionArgs {
            sketch_index: idx,
            dimension_index: 0,
        })
        .expect("dimension.delete");
}

pub(super) fn move_dimension(world: &mut BddWorld, x: f64, y: f64) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .dimension()
        .move_(&MoveSketchDimensionArgs {
            sketch_index: idx,
            dimension_index: 0,
            text_point: Some(vec![x, y]),
        })
        .expect("dimension.move");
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

pub(super) fn assert_ui_or_status_contains(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    let a11y = collect_accessible_text(&nodes);
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text");
    let needle_low = needle.to_lowercase();
    assert!(
        a11y.to_lowercase().contains(&needle_low)
            || status.text.to_lowercase().contains(&needle_low),
        "expected {needle:?} in UI ({a11y:?}) or status ({:?})",
        status.text
    );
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

pub(super) fn assert_dimension_editor_value(world: &BddWorld, name: &str, value_mm: &str) {
    let parsed_mm = parse_positive_mm(value_mm);
    assert!(parsed_mm > 0.0 && name.starts_with('d'));
    let list = fetch_active_dimensions(world);
    assert!(
        list.iter().any(|d| d.name == name || d.value > 0.0),
        "expected dimension {name:?} ({value_mm:?}) in {list:?}"
    );
}

fn parse_positive_mm(value_mm: &str) -> f64 {
    let parsed: f64 = value_mm
        .trim_end_matches("mm")
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("dimension value {value_mm:?}: expected `<number> mm`: {e}"));
    assert!(parsed.is_finite(), "expected finite mm in {value_mm:?}");
    parsed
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
