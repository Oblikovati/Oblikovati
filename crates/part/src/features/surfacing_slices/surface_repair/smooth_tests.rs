// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::mesh_tools::tests::{add_mesh, newest_mesh, values},
    *,
};
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{fixture, typed},
    },
    surfacing::mesh::{MeshRegion, RegionReach, test_sheets::sheet, weld_duplicate_vertices},
};

fn noise() -> TriangleMesh {
    sheet(10, |x, y| {
        if (x + y).round() as i64 % 2 == 0 {
            0.02
        } else {
            -0.02
        }
    })
}

fn smoothed(more: &[(&'static str, PanelValue)]) -> [TriangleMesh; 2] {
    let mut part = fixture();
    let mesh = add_mesh(&mut part, &noise());
    let before = weld_duplicate_vertices(&newest_mesh(&mut part), 1.0e-6).unwrap();
    part.panel(Kind::EditMesh, &values("Smooth", &[&mesh], more));
    [before, newest_mesh(&mut part)]
}

#[test]
fn a_restriction_limits_the_movement_and_the_row_tells_it() {
    let [before, after] = smoothed(&[]);
    assert!(greatest_travel(&before, &after) > 0.01);
    let limit = [
        (RESTRICT, PanelValue::Toggle(true)),
        (TRAVEL, typed("0.05 mm")),
    ];
    let [before, after] = smoothed(&limit);
    assert!((greatest_travel(&before, &after) - 0.005).abs() < 1e-9);
    assert_eq!(result_lines(&before, &after), ["Greatest: 0.0500 mm"]);
}

#[test]
fn the_panel_shows_the_settings_of_a_feature_again() {
    let region = MeshRegion {
        seeds: vec![[1.0, 2.0, 0.5]],
        reach: RegionReach::Radius(1.5),
        steps: Vec::new(),
    };
    let limits = SmoothLimits {
        frees_border: true,
        keeps_features: false,
        most_travel: Some(0.2),
        region: Some(region),
        feather: 0.4,
    };
    let values = shown(&limits);
    assert_eq!(values[BORDERS], PanelValue::Toggle(false));
    assert_eq!(values[TRAVEL], expr_val(0.2, "cm"));
    assert_eq!(values[RADIUS], expr_val(0.4, "cm"));
    assert!(is_shown(TRAVEL, &values) && is_shown(region::BRUSH, &values));
    assert!(!is_shown(region::ANGLE, &values) && !is_shown(result_map::RAMP, &values));
}

/// A file from before has only the passes and the strength.
#[test]
fn a_recipe_from_before_moves_each_vertex_that_is_not_on_the_border() {
    let mut part = fixture();
    add_mesh(&mut part, &noise());
    let args = json!({ "passes": 3, "strength": 0.5 });
    let source = SourceArgs {
        args: &args,
        kind: "editMesh",
    };
    assert_eq!(limits(&part.doc, source).unwrap(), SmoothLimits::default());
}
