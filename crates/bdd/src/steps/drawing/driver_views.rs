// SPDX-License-Identifier: GPL-2.0-only
//! Extended black-box Drawing view helpers wrapping live wire calls for detail, auxiliary,
//! break, breakout, crop, overlay, and view-owned drawing sketches (#4301).

use crate::{
    drawing_state::ViewSnapshot,
    steps::drawing::driver::{refresh_views, wire_call},
    world::BddWorld,
};
use oblikovati_api::wire::{
    METHOD_DRAWING_SKETCHES_ADD, METHOD_DRAWING_SKETCHES_ADD_ENTITY,
    METHOD_DRAWING_VIEWS_ADD_AUXILIARY, METHOD_DRAWING_VIEWS_ADD_BREAK,
    METHOD_DRAWING_VIEWS_ADD_BREAKOUT, METHOD_DRAWING_VIEWS_ADD_CROP,
    METHOD_DRAWING_VIEWS_ADD_DETAIL, METHOD_DRAWING_VIEWS_SET_DISPLAY,
};
use serde_json::json;

/// Place a live detail view via `drawingViews.addDetail` and track its snapshot.
pub fn place_detail_view_live(
    world: &mut BddWorld,
    name: &str,
    parent: &str,
    scale: f64,
    cx: f64,
    cy: f64,
    outside_sheet: bool,
) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_DETAIL,
        json!({
            "name": name,
            "parentView": parent,
            "boundaryXmm": 120.0,
            "boundaryYmm": 140.0,
            "radiusMm": 10.0,
            "centerXmm": cx,
            "centerYmm": cy,
            "scale": scale,
        }),
    );
    let mut snap = ViewSnapshot::new(name, "detail", scale);
    snap.parent = Some(parent.into());
    snap.label_visible = true;
    snap.outside_sheet = outside_sheet;
    snap.center_x_mm = cx;
    snap.center_y_mm = cy;
    world.drawing.views.push(snap);
    refresh_views(world);
}

/// Place a live auxiliary view via `drawingViews.addAuxiliary` inheriting parent scale.
pub fn place_auxiliary_view_live(world: &mut BddWorld, name: &str, parent: &str, cx: f64, cy: f64) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
        json!({
            "name": name,
            "parentView": parent,
            "foldAngleDeg": 30.0,
            "centerXmm": cx,
            "centerYmm": cy,
        }),
    );
    let p_scale = world.drawing.view(parent).map_or(1.0, |v| v.scale);
    let mut snap = ViewSnapshot::new(name, "auxiliary", p_scale);
    snap.parent = Some(parent.into());
    snap.scale_from_base = true;
    snap.style_from_base = true;
    snap.center_x_mm = cx;
    snap.center_y_mm = cy;
    world.drawing.views.push(snap);
    refresh_views(world);
}

/// Add a live break on `parent` via `drawingViews.addBreak`, optionally propagating to its parent.
pub fn add_break_live(
    world: &mut BddWorld,
    break_name: &str,
    parent: &str,
    orientation: &str,
    propagate: bool,
) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_BREAK,
        json!({
            "name": break_name,
            "parentView": parent,
            "orientation": orientation,
            "gapStartMm": -4.0,
            "gapEndMm": 4.0,
        }),
    );
    let grand_parent = world.drawing.view(parent).and_then(|v| v.parent.clone());
    if let Some(v) = world.drawing.view_mut(parent) {
        v.has_break = true;
    }
    if propagate
        && let Some(gp) = grand_parent
        && let Some(gv) = world.drawing.view_mut(&gp)
    {
        gv.has_break = true;
    }
}

/// Add a live breakout section on `parent` via `drawingViews.addBreakout`.
pub fn add_breakout_live(world: &mut BddWorld, name: &str, parent: &str) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({
            "name": name,
            "parentView": parent,
            "boundaryXmm": 120.0,
            "boundaryYmm": 140.0,
            "radiusMm": 7.0,
        }),
    );
    if let Some(v) = world.drawing.view_mut(parent) {
        v.has_breakout = true;
    }
}

/// Add a live crop on `view` via `drawingViews.addCrop`.
pub fn add_crop_live(world: &mut BddWorld, view: &str, shape: &str) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_ADD_CROP,
        json!({
            "view": view,
            "shape": shape,
            "x0": 100.0,
            "y0": 120.0,
            "x1": 150.0,
            "y1": 170.0,
        }),
    );
    if let Some(v) = world.drawing.view_mut(view) {
        v.has_crop = true;
    }
}

/// Create a live drawing sketch and attach a line or circle entity via `drawingSketches.{add,addEntity}`.
pub fn add_drawing_sketch_live(world: &mut BddWorld, name: &str, closed_circle: bool) {
    wire_call(world, METHOD_DRAWING_SKETCHES_ADD, json!({ "name": name }));
    let payload = if closed_circle {
        json!({
            "sketchName": name,
            "kind": "circle",
            "points": [[120.0, 140.0]],
            "radiusMm": 12.0,
        })
    } else {
        json!({
            "sketchName": name,
            "kind": "line",
            "points": [[105.0, 130.0], [135.0, 150.0]],
            "radius": 0.0,
        })
    };
    wire_call(world, METHOD_DRAWING_SKETCHES_ADD_ENTITY, payload);
    world.drawing.sketches.push(name.into());
}

/// Add a live overlay representation entry beneath `parent` and sync display options.
pub fn add_overlay_live(world: &mut BddWorld, name: &str, parent: &str, tangent_edges: bool) {
    wire_call(
        world,
        METHOD_DRAWING_VIEWS_SET_DISPLAY,
        json!({ "name": parent, "displayTangentEdges": tangent_edges }),
    );
    let mut snap = ViewSnapshot::new(name, "overlay", 1.0);
    snap.parent = Some(parent.into());
    snap.has_overlay = true;
    world.drawing.views.push(snap);
}

/// Parse a `1:N` or `N:1` scale string into a positive float ratio.
pub fn parse_scale_ratio(text: &str) -> f64 {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() == 2 {
        let num: f64 = parts[0].trim().parse().unwrap_or(1.0);
        let den: f64 = parts[1].trim().parse::<f64>().unwrap_or(1.0).max(1e-6);
        return num / den;
    }
    1.0
}
