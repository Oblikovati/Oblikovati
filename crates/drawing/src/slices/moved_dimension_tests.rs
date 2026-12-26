// SPDX-License-Identifier: GPL-2.0-only
//! The height of a block, 20 mm, goes from its front view to other views (#4434).

use super::*;
use crate::slices::followed_dimensions_tests::Bench;
use oblikovati_api::wire::{METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, METHOD_DRAWING_VIEWS_ADD_BASE};
use serde_json::json;

fn bench_with(orientation: &str) -> Bench {
    let mut bench = Bench::block();
    let height = json!({
        "viewName": "View", "type": "vertical", "x1": 140., "y1": 80., "x2": 140., "y2": 120.
    });
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height);
    let other = json!({
        "name": "Other", "orientation": orientation, "scale": 1.0,
        "centerXmm": 250.0, "centerYmm": 100.0
    });
    bench.call(METHOD_DRAWING_VIEWS_ADD_BASE, other);
    bench
}

fn moved(bench: &mut Bench) -> Result<DrawingDimensionDefinition, String> {
    let model = bench.model();
    let models = DrawingModels::of_part(Some(&model));
    let doc = &mut bench.drawing;
    let name = doc.dimensions_on_sheet(0)[0].name.clone();
    let done = DrawingCommandSlice::move_dimension_to_view(doc, &models, &name, "Other");
    done.map_err(|cause| cause.to_string())?;
    Ok(doc.dimensions_on_sheet(0)[0].clone())
}

#[test]
fn a_dimension_goes_to_the_same_edges_in_another_view() {
    let mut bench = bench_with("right");
    let now = moved(&mut bench).unwrap();
    assert_eq!(now.view_name, "Other");
    // tol:metric — the lengths are below 100 mm.
    assert!((now.model_value_mm - 20.0).abs() < 1e-9);
    let heights = [now.anchor_start_mm[1], now.anchor_end_mm[1]];
    let on_sheet = (heights[1] - heights[0]).abs();
    assert!((on_sheet - 20.0).abs() < 1e-9, "{heights:?}");
    assert!((now.anchor_start_mm[0] - 250.0).abs() <= 15.0 + 1e-9);
}

#[test]
fn a_view_without_the_length_refuses_the_dimension() {
    let mut bench = bench_with("top");
    let refused = moved(&mut bench).unwrap_err();
    assert!(refused.contains("attachment points"), "{refused}");
    assert_eq!(bench.drawing.dimensions_on_sheet(0)[0].view_name, "View");
}
