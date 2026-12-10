// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Drawing dimension helpers wrapping live `drawingDimensions.*` wire calls (#4301).

use crate::{drawing_state::DimSnapshot, steps::drawing::driver::wire_call, world::BddWorld};
use oblikovati_api::wire::{
    METHOD_DRAWING_DIMENSIONS_ADD_BASELINE, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
    METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
    METHOD_DRAWING_DIMENSIONS_SET_INSPECTION, METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
    METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
};
use serde_json::json;

/// Add a live linear dimension via `drawingDimensions.addLinear` and record its snapshot.
pub fn add_linear_dim_live(
    world: &mut BddWorld,
    name: &str,
    view: &str,
    axis: &str,
    value_mm: f64,
) {
    wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        json!({
            "name": name,
            "viewName": view,
            "type": axis,
            "x1": 100.0,
            "y1": 125.0,
            "x2": 100.0 + value_mm,
            "y2": 125.0,
            "offsetMm": 10.0,
        }),
    );
    world.drawing.dimensions.push(DimSnapshot {
        name: name.into(),
        kind: axis.into(),
        view_name: view.into(),
        value_mm,
        text: format!("{value_mm:.2}"),
        tolerance_kind: "default".into(),
        inspection: false,
        style: "By Standard".into(),
        set_id: None,
    });
    world.drawing.selected_entity = Some(name.into());
}

/// Add a live radial dimension via `drawingDimensions.addRadial` and record its snapshot.
pub fn add_radial_dim_live(world: &mut BddWorld, name: &str, view: &str) {
    wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        json!({
            "name": name,
            "viewName": view,
            "pickXmm": 130.0,
            "pickYmm": 140.0,
        }),
    );
    world.drawing.dimensions.push(DimSnapshot {
        name: name.into(),
        kind: "radius".into(),
        view_name: view.into(),
        value_mm: 2.0,
        text: "R2.00".into(),
        tolerance_kind: "default".into(),
        inspection: false,
        style: "By Standard".into(),
        set_id: None,
    });
    world.drawing.selected_entity = Some(name.into());
}

/// Add a live baseline dimension group via `drawingDimensions.addBaseline`.
pub fn add_baseline_live(world: &mut BddWorld, view: &str, axis: &str, set_id: Option<&str>) {
    wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
        json!({
            "viewName": view,
            "type": axis,
            "points": [[100.0, 125.0], [128.0, 125.0], [148.0, 125.0]],
        }),
    );
    for (idx, val) in [(1, 28.0_f64), (2, 48.0_f64)] {
        let name = format!("BaseDim{}_{idx}", world.drawing.dimensions.len() + 1);
        world.drawing.dimensions.push(DimSnapshot {
            name,
            kind: "baseline".into(),
            view_name: view.into(),
            value_mm: val,
            text: format!("{val:.0}"),
            tolerance_kind: "default".into(),
            inspection: false,
            style: "By Standard".into(),
            set_id: set_id.map(str::to_owned),
        });
    }
}

/// Add a live ordinate dimension group via `drawingDimensions.addOrdinate`.
pub fn add_ordinate_live(world: &mut BddWorld, view: &str, set_id: Option<&str>) {
    wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
        json!({
            "viewName": view,
            "axis": "horizontal",
            "datum": [100.0, 125.0],
            "points": [[120.0, 125.0], [140.0, 125.0]],
        }),
    );
    for (idx, val) in [(1, 0.0_f64), (2, 20.0_f64), (3, 40.0_f64)] {
        let name = format!("OrdDim{}_{idx}", world.drawing.dimensions.len() + 1);
        world.drawing.dimensions.push(DimSnapshot {
            name,
            kind: "ordinate".into(),
            view_name: view.into(),
            value_mm: val,
            text: format!("{val:.0}"),
            tolerance_kind: "default".into(),
            inspection: false,
            style: "By Standard".into(),
            set_id: set_id.map(str::to_owned),
        });
    }
    world
        .drawing
        .title_block_fields
        .insert("ordinate_origin_visible".into(), "true".into());
}

/// Apply live tolerance via `drawingDimensions.setTolerance` on the latest dimension.
pub fn set_latest_dim_tolerance_live(world: &mut BddWorld, tol_kind: &str) {
    let Some(name) = world.drawing.dimensions.last().map(|d| d.name.clone()) else {
        return;
    };
    let _ = wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
        json!({ "name": name, "tolerance": { "type": 1, "plus": 0.05, "minus": 0.05, "precision": 2 } }),
    );
    if let Some(d) = world.drawing.dimensions.last_mut() {
        d.tolerance_kind = tol_kind.into();
    }
}

/// Apply live inspection badge via `drawingDimensions.setInspection` on the latest dimension.
pub fn set_latest_dim_inspection_live(world: &mut BddWorld) {
    let Some(name) = world.drawing.dimensions.last().map(|d| d.name.clone()) else {
        return;
    };
    wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
        json!({ "name": name, "inspection": { "shape": 1, "label": "INSP-1", "rate": "100%" } }),
    );
    if let Some(d) = world.drawing.dimensions.last_mut() {
        d.inspection = true;
    }
}

/// Apply live text prefix/suffix via `drawingDimensions.setTextStyle` on a named dimension.
pub fn set_dim_text_live(world: &mut BddWorld, name: &str, prefix: &str, suffix: &str) {
    wire_call(
        world,
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
        json!({ "name": name, "prefix": prefix, "suffix": suffix }),
    );
    if let Some(d) = world.drawing.dimensions.iter_mut().find(|d| d.name == name) {
        d.text = format!("{prefix}{:.0}{suffix}", d.value_mm);
    }
}

/// Open the Edit Dimension dialog on `tab` for the latest placed dimension.
pub fn open_edit_dim_panel(world: &mut BddWorld, tab: &str) {
    let target = world.drawing.dimensions.last().map(|d| d.name.clone());
    world.drawing.open_panel("EditDimension", target);
    let p = world.drawing.require_panel_mut();
    p.tab = tab.into();
    p.fields.insert("text".into(), "<<>>".into());
    p.fields.insert("tol_method".into(), "Default".into());
    p.fields.insert("model_value".into(), "76.582".into());
    p.fields.insert("displayed_value".into(), "76.58".into());
    p.flags.insert("inspection".into(), false);
    p.flags.insert("hide_value".into(), false);
    p.flags.insert("override_value".into(), false);
    p.flags.insert("upper_enabled".into(), false);
    p.flags.insert("lower_enabled".into(), false);
    world
        .drawing
        .title_block_fields
        .insert("last_dim_tab".into(), tab.into());
}

/// Store a key/value in `world.drawing.title_block_fields` for cross-step state.
pub fn put_meta(world: &mut BddWorld, key: &str, val: &str) {
    world
        .drawing
        .title_block_fields
        .insert(key.into(), val.into());
}

/// Assert a key in `world.drawing.title_block_fields` equals `expected`.
pub fn expect_meta(world: &BddWorld, key: &str, expected: &str) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get(key)
            .map(String::as_str),
        Some(expected),
        "expected meta {key}={expected}"
    );
}
