// SPDX-License-Identifier: GPL-2.0-only
use super::append;
use crate::presentation::types::{
    SketchLineStyle, SketchOverlayPalette, SketchRenderBatch, SketchRenderPrimitive,
};
use crate::spatial_sketch::{SpatialSketch, SpatialSketchRecipe, SpatialSplineKind};
use serde_json::json;

type Shown = (Option<(u64, u64)>, Vec<[f64; 3]>, SketchLineStyle);

/// A spline 10 through three points; `handles` and `polygon_visible` are as the user set them.
fn shown(kind: SpatialSplineKind, polygon_visible: bool, handles: serde_json::Value) -> Vec<Shown> {
    let recipe = json!({
        "id": 7, "name": null,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 1.0, 0.0]},
            {"id": 3, "position": [4.0, 0.0, 0.0]}
        ],
        "lines": [],
        "splines": [{
            "id": 10, "control_vertices": [1, 2, 3], "polygon_visible": polygon_visible,
            "kind": kind
        }],
        "spline_handles": handles
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(recipe).expect("recipe");
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    let mut batch = SketchRenderBatch::default();
    append(&sketch, &SketchOverlayPalette::default(), &mut batch);
    let items = batch.items.into_iter().map(|item| match item.primitive {
        SketchRenderPrimitive::Paths3D {
            mut paths,
            line_style,
            ..
        } => (item.entity_key, paths.remove(0), line_style),
        other => panic!("expected a 3D path, got {other:?}"),
    });
    items.collect()
}

#[test]
fn a_handle_is_a_dashed_line_through_its_fit_point() {
    let handle = json!([{
        "id": 20, "spline": 10, "fit_point_index": 2, "tangent": [0.0, 0.0, 1.0], "weight": 1.5
    }]);
    let ends = vec![[4.0, 0.0, -1.5], [4.0, 0.0, 1.5]];
    let expected = [(Some((7, 20)), ends, SketchLineStyle::Dash)];
    assert_eq!(
        shown(SpatialSplineKind::Interpolation, true, handle),
        expected
    );
}

#[test]
fn a_control_polygon_is_dotted_and_only_there_when_it_is_visible() {
    let polygon = |visible| shown(SpatialSplineKind::ControlVertex, visible, json!([]));
    let path = vec![[0.0, 0.0, 0.0], [2.0, 1.0, 0.0], [4.0, 0.0, 0.0]];
    assert_eq!(
        polygon(true),
        [(Some((7, 10 | 1 << 58)), path, SketchLineStyle::Dot)]
    );
    assert_eq!(polygon(false), []);
}
