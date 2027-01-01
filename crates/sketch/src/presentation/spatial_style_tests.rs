// SPDX-License-Identifier: GPL-2.0-only
use super::SpatialCurveLooks;
use crate::presentation::types::{SketchLineStyle, SketchOverlayPalette};
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::{SpatialSketch, SpatialSketchFixConstraint, SpatialSketchRecipe};
use oblikovati_api::types::{OVERRIDE_COLOR_SOURCE, Rgba};
use serde_json::json;

/// The line 10 has a format, the construction line 11 has only a weight, and 12 is usual.
fn sketch() -> SpatialSketch {
    let line = |id: u64, construction: bool| json!({"id": id, "endpoints": [1, 2], "construction": construction});
    let color = json!({"r": 255, "g": 0, "b": 0, "opacity": 1.0, "source": OVERRIDE_COLOR_SOURCE});
    let usual = serde_json::to_value(oblikovati_api::types::Color::default()).expect("color");
    let recipe = json!({
        "id": 1, "name": null,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 0.0, 0.0]}
        ],
        "lines": [line(10, false), line(11, true), line(12, false)],
        "intersection_curves": [
            {"id": 16, "endpoints": [1, 2]}, {"id": 17, "endpoints": [1, 2], "construction": true}
        ],
        "included_curves": [
            {"id": 13, "endpoints": [1, 2], "construction": true},
            {"id": 14, "endpoints": [1, 2], "construction": true, "link_broken": true}
        ],
        "curve_formats": [
            {"curve": 10, "format": {"lineType": "Dotted", "overrideColor": color, "lineWeight": 1.5}},
            {"curve": 11, "format": {"overrideColor": usual, "lineWeight": 0.5}}
        ]
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(recipe).expect("recipe");
    SpatialSketch::from_recipe(&recipe).expect("sketch")
}

fn look(id: u64, formats_hidden: bool) -> (Rgba, SketchLineStyle, f64) {
    let sketch = sketch();
    let looks = SpatialCurveLooks::read(&sketch, formats_hidden);
    let look = looks.of(SketchEntityId(id), &SketchOverlayPalette::default());
    (look.color, look.line_style, look.width)
}

#[test]
fn a_curve_has_its_own_format_and_construction_is_dashed() {
    let palette = SketchOverlayPalette::default();
    let red = Rgba {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    assert_eq!(look(10, false), (red, SketchLineStyle::Dot, 4.0));
    let construction = (palette.construction.clone(), SketchLineStyle::Dash, 2.0);
    assert_eq!(look(11, false), construction);
    let usual = (palette.geometry.clone(), SketchLineStyle::Solid, 1.0);
    assert_eq!(look(12, false), usual);
}

#[test]
fn a_linked_copy_of_an_edge_is_a_full_line_in_the_projected_color() {
    let palette = SketchOverlayPalette::default();
    let linked = (palette.projected.clone(), SketchLineStyle::Solid, 1.0);
    assert_eq!(look(13, false), linked);
    let free = (palette.construction.clone(), SketchLineStyle::Dash, 1.0);
    assert_eq!(look(14, false), free);
}

#[test]
fn an_intersection_of_surfaces_has_the_projected_color() {
    let palette = SketchOverlayPalette::default();
    let crossing = (palette.projected.clone(), SketchLineStyle::Solid, 1.0);
    assert_eq!(look(16, false), crossing);
    let construction = (palette.construction.clone(), SketchLineStyle::Dash, 1.0);
    assert_eq!(look(17, false), construction);
}

#[test]
fn a_fixed_curve_has_the_color_of_geometry_that_cannot_move() {
    let fix = SpatialSketchFixConstraint {
        id: SketchEntityId(20),
        entity: SketchEntityId(12),
        hidden: false,
    };
    let sketch = sketch().with_fix_constraints(vec![fix]).expect("fix");
    let palette = SketchOverlayPalette {
        fully_constrained: Rgba {
            r: 0.5,
            g: 0.25,
            b: 0.75,
            a: 1.0,
        },
        ..SketchOverlayPalette::default()
    };
    let looks = SpatialCurveLooks::read(&sketch, false);
    let fixed = looks.of(SketchEntityId(12), &palette).color;
    assert_eq!(fixed, palette.fully_constrained);
    let construction = looks.of(SketchEntityId(11), &palette).color;
    assert_ne!(construction, palette.fully_constrained);
}

#[test]
fn hidden_formats_leave_the_usual_look() {
    let palette = SketchOverlayPalette::default();
    let usual = (palette.geometry.clone(), SketchLineStyle::Solid, 1.0);
    assert_eq!(look(10, true), usual);
    let construction = (palette.construction.clone(), SketchLineStyle::Dash, 1.0);
    assert_eq!(look(11, true), construction);
}
