// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire helpers for the `general_dimension` drawing BDD suite.

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, list_dimensions, record_wire, refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{
    AddLinearDimensionArgs, AddRadialDimensionArgs, SetDimensionTextStyleArgs,
};

pub(super) fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

pub(super) fn place_linear_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addLinear");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_linear(&AddLinearDimensionArgs {
            name: name.into(),
            view_name: view.clone(),
            type_: dim_type.into(),
            x1: 0.0,
            y1: 0.0,
            x2: if dim_type == "vertical" { 0.0 } else { 20.0 },
            y2: if dim_type == "vertical" { 20.0 } else { 0.0 },
            offset_mm: 12.0,
        });
    refresh_drawing_state(world);
    let count = list_dimensions(world).len().max(1);
    world
        .drawing
        .counters
        .insert("general_dim.count".into(), count);
    world.drawing.selected_entity = Some(name.into());
    set_kv(world, "general_dim.last_kind", dim_type);
    set_kv(world, "general_dim.last_view", view);
    set_flag(world, "general_dim.placed", true);
    set_flag(world, "general_dim.arrowheads_inside", true);
}

pub(super) fn place_radial_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addRadial");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_radial(&AddRadialDimensionArgs {
            name: name.into(),
            view_name: view.clone(),
            type_: dim_type.into(),
            pick_xmm: 10.0,
            pick_ymm: 10.0,
        });
    refresh_drawing_state(world);
    let count = list_dimensions(world).len().max(1);
    world
        .drawing
        .counters
        .insert("general_dim.count".into(), count);
    world.drawing.selected_entity = Some(name.into());
    set_kv(world, "general_dim.last_kind", dim_type);
    set_kv(world, "general_dim.last_view", view);
    set_flag(world, "general_dim.placed", true);
}

pub(super) fn set_text_style_wire(world: &mut BddWorld, hide_value: Option<bool>) {
    let name = world
        .drawing
        .selected_entity
        .clone()
        .unwrap_or_else(|| "Dim1".into());
    record_wire(world, "drawingDimensions.setTextStyle");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .set_text_style(&SetDimensionTextStyleArgs {
            name,
            hide_value: hide_value.map(Box::new),
            ..Default::default()
        });
    refresh_drawing_state(world);
}
