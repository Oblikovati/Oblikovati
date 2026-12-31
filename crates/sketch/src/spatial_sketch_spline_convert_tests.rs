// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe, SpatialSplineKind};
use crate::sketch::SketchEntityId;
use serde_json::json;

const SPLINE: SketchEntityId = SketchEntityId(10);

/// An interpolation spline with a handle that is parallel to Z.
fn sketch() -> SpatialSketch {
    let recipe = json!({
        "id": 7, "name": null,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 1.0, 0.0]},
            {"id": 3, "position": [4.0, 0.0, 0.0]}
        ],
        "lines": [],
        "splines": [{
            "id": 10, "control_vertices": [1, 2, 3], "polygon_visible": false,
            "kind": SpatialSplineKind::Interpolation
        }],
        "spline_handles": [{
            "id": 20, "spline": 10, "fit_point_index": 0, "tangent": [0.0, 0.0, 1.0], "weight": 1.0
        }],
        "axis_constraints": [{"id": 30, "line": 10, "axis": "Z"}]
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(recipe).expect("recipe");
    SpatialSketch::from_recipe(&recipe).expect("sketch")
}

#[test]
fn a_spline_with_control_vertices_has_no_handle_and_shows_its_polygon() {
    let before = sketch();
    let after = before
        .with_converted_spline(SPLINE, false)
        .expect("converted");
    let spline = after.spline(SPLINE).expect("spline");
    assert!(!spline.is_interpolation() && spline.polygon_visible);
    let recipe = after.recipe();
    assert_eq!(recipe.spline_handles, []);
    assert!(recipe.axis_constraints.is_empty());
    assert_eq!(recipe.points, before.recipe().points);
}

#[test]
fn a_spline_changes_back_but_not_to_the_kind_that_it_has() {
    assert!(sketch().with_converted_spline(SPLINE, true).is_none());
    let control = sketch().with_converted_spline(SPLINE, false);
    let back = control
        .expect("control")
        .with_converted_spline(SPLINE, true);
    let back = back.expect("interpolation");
    assert!(back.spline(SPLINE).expect("spline").is_interpolation());
}
