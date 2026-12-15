// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and live-canvas helpers for the `general_dimension` drawing BDD suite.

use crate::{
    steps::drawing::helpers::{ensure_base_view, record_wire, refresh_drawing_state},
    world::BddWorld,
};
use oblikovati_api::wire::{AddLinearDimensionArgs, AddRadialDimensionArgs};

pub(super) fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

pub(super) fn canvas_point(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds")
        .center();
    [center[0].saturating_add(dx), center[1].saturating_add(dy)]
}

pub(super) fn place_linear_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addLinear");
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_linear(&AddLinearDimensionArgs {
            name: name.into(),
            view_name: view,
            type_: dim_type.into(),
            x1: 0.0,
            y1: 0.0,
            x2: if dim_type == "vertical" { 0.0 } else { 20.0 },
            y2: if dim_type == "vertical" { 20.0 } else { 0.0 },
            offset_mm: 12.0,
        })
        .expect("drawingDimensions.addLinear should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.into());
}

pub(super) fn place_radial_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addRadial");
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_radial(&AddRadialDimensionArgs {
            name: name.into(),
            view_name: view,
            type_: dim_type.into(),
            pick_xmm: 10.0,
            pick_ymm: 10.0,
        })
        .expect("drawingDimensions.addRadial should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.into());
}
