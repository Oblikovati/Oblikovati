// SPDX-License-Identifier: GPL-2.0-only
//! A sweep along a curve on a face follows the smooth curve that the window draws (#4308).

use super::sketch3d_downstream_features::{
    add_circle_sketch, append_feature, eval_volume, spatial_from_json,
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        sketch_sweep::SketchSweepDefinition,
    },
    sketch::{SketchEntityId, SketchPlane},
    tests::harness::document_snapshot,
};
use serde_json::json;
use std::f64::consts::PI;

const PROFILE_RADIUS: f64 = 0.2;

fn forward(curve: u64) -> Vec<SketchDirectedCurve> {
    let curve = SketchEntityId(curve);
    vec![SketchDirectedCurve {
        curve,
        reversed: false,
    }]
}

fn length(points: &[[f64; 3]]) -> f64 {
    let step = |p: &[[f64; 3]]| (p[1][0] - p[0][0]).hypot(p[1][2] - p[0][2]);
    points.windows(2).map(step).sum()
}

#[test]
fn sweep_volume_is_the_profile_area_times_the_length_of_the_drawn_curve() {
    let mut snapshot = document_snapshot::empty_snapshot();
    let (center, circle) = (SketchEntityId(10), SketchEntityId(11));
    let (profile, path) = (DocumentSketchId(1), DocumentSketchId(2));
    let plane = SketchPlane::xy();
    add_circle_sketch(
        &mut snapshot,
        profile,
        "Profile",
        plane,
        center,
        circle,
        PROFILE_RADIUS,
    );
    // The curve starts in the direction of Z, thus the profile is square to it.
    let spatial = spatial_from_json(json!({
        "id": 2, "name": "On face", "lines": [],
        "points": [
            {"id": 101, "position": [0.0, 0.0, 0.0]},
            {"id": 102, "position": [0.0, 0.0, 2.0]},
            {"id": 103, "position": [1.5, 0.0, 4.0]}
        ],
        "curves_on_face": [
            {"id": 201, "ordinal": 1, "face_index": 0, "fit_points": [101, 102, 103]}
        ]
    }));
    let curve = &spatial.curves_on_face()[0];
    let drawn = length(&spatial.curve_on_face_samples(curve).expect("samples"));
    snapshot.sketches.add_spatial(spatial).unwrap();
    let selection = SketchPrismSelection {
        outer: forward(11),
        holes: Vec::new(),
    };
    let sweep = SketchSweepDefinition::new(profile, selection, path, forward(201)).unwrap();
    let reads = sweep.reads(&snapshot).unwrap();
    let definition = PartFeatureDefinition::SketchSweep(Box::new(sweep));
    append_feature(&mut snapshot, FeatureId(1), "Sweep", definition, reads);
    let expected = PI * PROFILE_RADIUS * PROFILE_RADIUS * drawn;
    let actual = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (actual - expected).abs() < 1e-3 * expected,
        "volume {actual}, expected {expected}"
    );
}
