// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch format & text steps (#4306).

use crate::world::BddWorld;
use oblikovati_api::{
    types::SketchFormatModes,
    wire::{
        AddConstraintArgs, AddTextArgs, SetSketchPropertyArgs, SetTextFontArgs, SketchArgs,
        SketchFormatModesView,
    },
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

pub(super) fn add_text(world: &mut BddWorld, text: &str, height: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_text(&AddTextArgs {
            sketch_index: idx,
            anchor: Some(vec![0.0, 0.0]),
            text: text.into(),
            height: height.into(),
            ..Default::default()
        })
        .expect("sketch.addText");
}

pub(super) fn set_text_font(world: &mut BddWorld, family: &str) {
    let idx = ensure_active_sketch(world);
    let entity_id = first_text_entity_id(world, idx).unwrap_or_else(|| {
        add_text(world, "Label", "5 mm");
        first_text_entity_id(world, idx).unwrap_or(1)
    });
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_text_font(&SetTextFontArgs {
            sketch_index: idx,
            entity_id,
            family: family.into(),
            path: String::new(),
        })
        .expect("sketch.setTextFont");
}

pub(super) fn close_text_panel(world: &mut BddWorld) {
    if world.click_widget("Cancel").is_err() {
        tap_key(world, "Escape");
    }
    let _ = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        let nodes = world.query_widgets().ok()?;
        nodes.iter().all(|n| n.name != "Cancel").then_some(())
    });
}

pub(super) fn select_first_sketch_entity(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    if let Some(entity) = active_sketch_entities(world)
        .into_iter()
        .find(|e| !e.reference)
    {
        let _ = client.model().select(&oblikovati_api::wire::SelectArgs {
            refs: Some(vec![entity.reference_key]),
            mode: "replace".into(),
        });
    }
    let _ = idx;
}

pub(super) fn open_geometry_properties(world: &mut BddWorld) {
    if world.find_widget("Line Color").is_ok() {
        return;
    }
    world
        .right_click_widget("Sketch1")
        .expect("right-click Sketch1 in Model Browser");
    crate::steps::expect::text_shown(world, &["Properties"]);
    click_ui(world, "Properties");
    crate::steps::expect::text_shown(world, &["Line Color", "Line Type", "Line Weight"]);
}

pub(super) fn set_sketch_property(world: &mut BddWorld, property: &str, value: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .set_property(&SetSketchPropertyArgs {
            sketch_index: idx,
            property: property.into(),
            value: value.into(),
        })
        .expect("sketch.setProperty");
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

fn first_text_entity_id(world: &BddWorld, idx: i64) -> Option<u64> {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    listed
        .entities
        .as_deref()
        .and_then(|s| s.iter().find(|e| e.kind == "text"))
        .map(|e| e.id)
}
