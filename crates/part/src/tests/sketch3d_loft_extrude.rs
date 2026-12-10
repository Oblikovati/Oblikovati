// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end Martensite B-Rep tests for #4190:
//! 3D Sketch Loft, qualifying coplanar 3D Sketch loop Extrude, and named decline paths.

use super::sketch3d_downstream_features::{
    add_circle_sketch, append_feature, eval_has_body, eval_volume, spatial_from_json,
    try_eval_volume,
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        sketch_loft::{
            SketchLoftCenterLine, SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe,
            SketchLoftSection,
        },
        sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
        sketch_sweep::SketchSweepDefinition,
        work_geometry::DatumLength,
    },
    sketch::{SketchEntityId, SketchPlane},
    spatial_sketch::SpatialSketch,
    tests::harness::document_snapshot,
};
use serde_json::json;
use std::f64::consts::PI;

fn dc(id: u64) -> SketchDirectedCurve {
    SketchDirectedCurve {
        curve: SketchEntityId(id),
        reversed: false,
    }
}

fn z_extrude(depth: f64) -> [DatumLength; 3] {
    [
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.0),
        DatumLength::Constant(depth),
    ]
}

#[test]
fn spatial_loft_supports_3d_circles_centerline_edit_recompute_and_recipe_roundtrip() {
    let mut snapshot = document_snapshot::empty_snapshot();
    add_circle_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Base2D",
        SketchPlane::xy(),
        SketchEntityId(10),
        SketchEntityId(11),
        2.0,
    );
    let spatial_top = spatial_from_json(json!({
        "id": 2,
        "name": "3D Top",
        "points": [],
        "lines": [],
        "circles": [{
            "id": 21,
            "center": [0.0, 0.0, 4.0],
            "normal": [0.0, 0.0, 1.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 1.0
        }]
    }));
    snapshot.sketches.add_spatial(spatial_top).unwrap();

    let spatial_guide = spatial_from_json(json!({
        "id": 3,
        "name": "3D Guide",
        "points": [
            {"id": 30, "position": [0.0, 0.0, 0.0]},
            {"id": 31, "position": [0.0, 0.0, 4.0]}
        ],
        "lines": [{"id": 32, "endpoints": [30, 31]}]
    }));
    snapshot.sketches.add_spatial(spatial_guide).unwrap();

    let loft = SketchLoftDefinition::new([
        SketchLoftSection {
            sketch: DocumentSketchId(1),
            circle: SketchEntityId(11),
        },
        SketchLoftSection {
            sketch: DocumentSketchId(2),
            circle: SketchEntityId(21),
        },
    ])
    .unwrap()
    .with_center_line(SketchLoftCenterLine {
        sketch: DocumentSketchId(3),
        line: SketchEntityId(32),
    })
    .unwrap();
    let recipe_json = serde_json::to_string(loft.recipe()).unwrap();
    let decoded: SketchLoftRecipe = serde_json::from_str(&recipe_json).unwrap();
    let restored_loft = SketchLoftDefinition::from_recipe(decoded).unwrap();
    let reads = restored_loft.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "Loft1",
        PartFeatureDefinition::SketchLoft(Box::new(restored_loft)),
        reads,
    );

    let expected_vol = PI * 4.0 / 3.0 * (4.0 + 2.0 + 1.0);
    let actual_vol = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (actual_vol - expected_vol).abs() < 1e-3,
        "3D Loft frustum volume {actual_vol} vs expected {expected_vol}"
    );

    let edited_top = spatial_from_json(json!({
        "id": 2,
        "name": "3D Top",
        "points": [],
        "lines": [],
        "circles": [{
            "id": 21,
            "center": [0.0, 0.0, 4.0],
            "normal": [0.0, 0.0, 1.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 2.0
        }]
    }));
    let restored_top = SpatialSketch::from_recipe(&edited_top.recipe()).unwrap();
    snapshot.sketches.replace_spatial(restored_top).unwrap();
    let expected_cyl = PI * 4.0 * 4.0;
    let actual_cyl = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (actual_cyl - expected_cyl).abs() < 1e-3,
        "recomputed 3D Loft cylinder volume {actual_cyl} vs expected {expected_cyl}"
    );

    let bad_top = spatial_from_json(json!({
        "id": 2,
        "name": "3D Top",
        "points": [],
        "lines": [],
        "circles": [{
            "id": 21,
            "center": [0.0, 0.0, 4.0],
            "normal": [0.0, 0.0, 1.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 1.0,
            "construction": true
        }]
    }));
    let mut bad_snap = snapshot.clone();
    bad_snap.sketches.replace_spatial(bad_top).unwrap();
    assert!(try_eval_volume(&bad_snap, FeatureId(1)).is_err());

    let surf_loft = SketchLoftDefinition::new([
        SketchLoftSection {
            sketch: DocumentSketchId(1),
            circle: SketchEntityId(11),
        },
        SketchLoftSection {
            sketch: DocumentSketchId(2),
            circle: SketchEntityId(21),
        },
    ])
    .unwrap()
    .with_output(SketchLoftOutput::Surface);
    let mut surf_snap = document_snapshot::empty_snapshot();
    surf_snap.sketches = snapshot.sketches.clone();
    let sreads = surf_loft.reads(&surf_snap).unwrap();
    append_feature(
        &mut surf_snap,
        FeatureId(1),
        "LoftSurf1",
        PartFeatureDefinition::SketchLoft(Box::new(surf_loft)),
        sreads,
    );
    assert!(eval_has_body(&surf_snap, FeatureId(1)));
}

#[test]
fn coplanar_spatial_sketch_extrude_builds_valid_solid_and_declines_non_coplanar_loop() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let spatial = spatial_from_json(json!({
        "id": 5,
        "name": "3D Coplanar",
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]},
            {"id": 2, "position": [4.0 * s, 0.0, 4.0 * s]},
            {"id": 3, "position": [4.0 * s, 3.0, 4.0 * s]},
            {"id": 4, "position": [0.0, 3.0, 0.0]}
        ],
        "lines": [
            {"id": 11, "endpoints": [1, 2]},
            {"id": 12, "endpoints": [2, 3]},
            {"id": 13, "endpoints": [3, 4]},
            {"id": 14, "endpoints": [4, 1]}
        ]
    }));
    let mut snapshot = document_snapshot::empty_snapshot();
    snapshot.sketches.add_spatial(spatial.clone()).unwrap();

    let selection = SketchPrismSelection {
        outer: [11, 12, 13, 14].into_iter().map(dc).collect(),
        holes: Vec::new(),
    };
    let prism = SketchPrismDefinition::new(DocumentSketchId(5), selection, z_extrude(2.0)).unwrap();
    let reads = prism.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "Extrusion1",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
        reads,
    );

    let vol = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (vol - 24.0).abs() < 1e-4,
        "tilted 4x3x2 prism volume {vol} vs 24.0"
    );

    let twisted = spatial
        .with_moved_point(SketchEntityId(3), [4.0 * s, 3.0, 4.0 * s + 0.5])
        .unwrap();
    snapshot.sketches.replace_spatial(twisted).unwrap();
    let err = try_eval_volume(&snapshot, FeatureId(1))
        .expect_err("non-coplanar 3D loop must be declined");
    assert!(
        err.contains("non-coplanar"),
        "expected non-coplanar diagnostic, got: {err}"
    );
}

#[test]
fn coplanar_spatial_circle_and_declines_cover_all_validation_paths() {
    let spatial = spatial_from_json(json!({
        "id": 6,
        "name": "3D Circ",
        "points": [],
        "lines": [],
        "circles": [{
            "id": 41,
            "center": [1.0, 2.0, 3.0],
            "normal": [0.0, 1.0, 0.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 1.5
        }]
    }));
    let mut snapshot = document_snapshot::empty_snapshot();
    snapshot.sketches.add_spatial(spatial).unwrap();
    let sel = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(41),
            reversed: false,
        }],
        holes: Vec::new(),
    };
    let prism = SketchPrismDefinition::new(
        DocumentSketchId(6),
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(4.0),
        ],
    )
    .unwrap();
    let reads = prism.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "ExtrusionCirc",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
        reads,
    );
    let vol = eval_volume(&snapshot, FeatureId(1));
    let expected = PI * 1.5 * 1.5 * 4.0;
    assert!(
        (vol - expected).abs() < 1e-3,
        "3D circle extrude {vol} vs {expected}"
    );

    let bad_sk = spatial_from_json(json!({
        "id": 6,
        "name": "3D Circ",
        "points": [],
        "lines": [],
        "circles": [{
            "id": 41,
            "center": [1.0, 2.0, 3.0],
            "normal": [0.0, 1.0, 0.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 1.5,
            "construction": true
        }]
    }));
    snapshot.sketches.replace_spatial(bad_sk).unwrap();
    assert!(try_eval_volume(&snapshot, FeatureId(1)).is_err());

    let mut disc = document_snapshot::empty_snapshot();
    add_circle_sketch(
        &mut disc,
        DocumentSketchId(1),
        "Prof",
        SketchPlane::xy(),
        SketchEntityId(10),
        SketchEntityId(11),
        0.5,
    );
    let disc_sk = spatial_from_json(json!({
        "id": 2,
        "name": "3D Disc",
        "points": [
            {"id": 101, "position": [0.0, 0.0, 0.0]},
            {"id": 102, "position": [0.0, 0.0, 2.0]},
            {"id": 103, "position": [5.0, 0.0, 2.0]},
            {"id": 104, "position": [5.0, 0.0, 4.0]}
        ],
        "lines": [
            {"id": 201, "endpoints": [101, 102]},
            {"id": 202, "endpoints": [103, 104]}
        ]
    }));
    disc.sketches.add_spatial(disc_sk).unwrap();
    let bad_sweep = SketchSweepDefinition::new(
        DocumentSketchId(1),
        SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: SketchEntityId(11),
                reversed: false,
            }],
            holes: Vec::new(),
        },
        DocumentSketchId(2),
        vec![
            SketchDirectedCurve {
                curve: SketchEntityId(201),
                reversed: false,
            },
            SketchDirectedCurve {
                curve: SketchEntityId(202),
                reversed: false,
            },
        ],
    )
    .unwrap();
    let bread = bad_sweep.reads(&disc).unwrap();
    append_feature(
        &mut disc,
        FeatureId(1),
        "BadSweep",
        PartFeatureDefinition::SketchSweep(Box::new(bad_sweep)),
        bread,
    );
    assert!(try_eval_volume(&disc, FeatureId(1)).is_err());
}

#[test]
fn coplanar_spatial_arc_with_hole_and_loft_decline_paths() {
    use std::f64::consts::PI;
    // Closed D-shape in XZ plane: line (0,0,0)->(0,0,4) + 180-deg arc centered at (0,0,2), radius 2,
    // plus an inner circular hole of radius 0.5 centered at (0.8, 0.0, 2.0).
    let spatial = spatial_from_json(json!({
        "id": 7,
        "name": "3D Arc + Hole",
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]},
            {"id": 2, "position": [0.0, 0.0, 4.0]},
            {"id": 3, "position": [0.0, 0.0, 2.0]}
        ],
        "lines": [
            {"id": 10, "endpoints": [2, 1]},
            {"id": 13, "endpoints": [1, 2], "construction": true}
        ],
        "arcs": [{
            "id": 11,
            "center": 3,
            "start": 1,
            "end": 2,
            "normal": [0.0, -1.0, 0.0],
            "radius": 2.0,
            "sweep_radians": PI
        }],
        "circles": [{
            "id": 12,
            "center": [0.8, 0.0, 2.0],
            "normal": [0.0, -1.0, 0.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 0.5
        }]
    }));
    let mut snapshot = document_snapshot::empty_snapshot();
    snapshot.sketches.add_spatial(spatial).unwrap();
    let sel = SketchPrismSelection {
        outer: vec![
            SketchDirectedCurve {
                curve: SketchEntityId(11),
                reversed: false,
            },
            SketchDirectedCurve {
                curve: SketchEntityId(10),
                reversed: false,
            },
        ],
        holes: vec![vec![SketchDirectedCurve {
            curve: SketchEntityId(12),
            reversed: false,
        }]],
    };
    let prism = SketchPrismDefinition::new(
        DocumentSketchId(7),
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap();
    let reads = prism.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "ExtrusionD",
        PartFeatureDefinition::SketchPrism(Box::new(prism)),
        reads,
    );
    let expected = (0.5 * PI * 4.0 - PI * 0.25) * 2.0;
    let actual = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (actual - expected).abs() < 1e-2,
        "coplanar 3D arc+hole volume {actual} vs {expected}"
    );

    // Loft missing circle & construction centerline declines across two distinct 3D sketches.
    let second = spatial_from_json(json!({
        "id": 8,
        "name": "3D Top 2",
        "points": [],
        "lines": [],
        "circles": [{
            "id": 22,
            "center": [0.8, 3.0, 2.0],
            "normal": [0.0, -1.0, 0.0],
            "x_axis": [1.0, 0.0, 0.0],
            "radius": 0.5
        }]
    }));
    snapshot.sketches.add_spatial(second).unwrap();
    let bad_loft_sec = SketchLoftDefinition::new([
        SketchLoftSection {
            sketch: DocumentSketchId(7),
            circle: SketchEntityId(999),
        },
        SketchLoftSection {
            sketch: DocumentSketchId(8),
            circle: SketchEntityId(22),
        },
    ])
    .unwrap();
    assert!(
        bad_loft_sec
            .resolve(&snapshot, &Default::default())
            .is_err()
    );

    let third = spatial_from_json(json!({
        "id": 9,
        "name": "3D Const Guide",
        "points": [
            {"id": 31, "position": [0.8, 0.0, 2.0]},
            {"id": 32, "position": [0.8, 3.0, 2.0]}
        ],
        "lines": [{"id": 33, "endpoints": [31, 32], "construction": true}]
    }));
    snapshot.sketches.add_spatial(third).unwrap();
    let bad_loft_cl = SketchLoftDefinition::new([
        SketchLoftSection {
            sketch: DocumentSketchId(7),
            circle: SketchEntityId(12),
        },
        SketchLoftSection {
            sketch: DocumentSketchId(8),
            circle: SketchEntityId(22),
        },
    ])
    .unwrap()
    .with_center_line(SketchLoftCenterLine {
        sketch: DocumentSketchId(9),
        line: SketchEntityId(33),
    })
    .unwrap();
    assert!(bad_loft_cl.resolve(&snapshot, &Default::default()).is_err());
}
