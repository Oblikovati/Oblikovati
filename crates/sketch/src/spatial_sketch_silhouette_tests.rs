// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;

/// A silhouette with one line and one quarter of a circle with a radius of 2.
fn curve() -> SpatialSketchSilhouetteCurve {
    let quarter = SpatialSilhouetteArc {
        round: Some([[0.0; 3], [0.0, 0.0, 1.0]]),
        path: vec![[2.0, 0.0, 0.0], [1.2, 1.6, 0.0], [0.0, 2.0, 0.0]],
    };
    SpatialSketchSilhouetteCurve {
        id: SketchEntityId(10),
        ordinal: 1,
        body_name: "Solid1".into(),
        direction_label: "Z Axis".into(),
        direction: [0.0, 0.0, 1.0],
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments: vec![[[-3.0, -2.0, 1.0], [3.0, -2.0, 1.0]]],
        arcs: vec![quarter],
        construction: false,
    }
}

#[test]
fn a_silhouette_needs_a_finite_line_or_curve() {
    curve().validate().expect("a line and an arc");
    let mut empty = curve();
    (empty.segments, empty.arcs) = (Vec::new(), Vec::new());
    assert!(empty.validate().unwrap_err().contains("at least one"));
    let mut short = curve();
    short.arcs[0].path.truncate(2);
    assert!(short.validate().unwrap_err().contains("three or more"));
    let mut endless = curve();
    endless.arcs[0].path[1][2] = f64::INFINITY;
    assert!(endless.validate().unwrap_err().contains("inf"));
}

#[test]
fn only_a_single_round_curve_has_a_radius() {
    assert_eq!(curve().radius(), 0.0);
    let mut round = curve();
    round.segments.clear();
    assert_eq!(round.radius(), 2.0);
    round.arcs[0].round = None;
    assert_eq!(round.radius(), 0.0);
}

#[test]
fn a_file_without_curved_parts_still_opens() {
    let mut old = curve();
    old.arcs.clear();
    let text = serde_json::to_string(&old).unwrap();
    assert!(!text.contains("arcs"), "{text}");
    let read: SpatialSketchSilhouetteCurve = serde_json::from_str(&text).unwrap();
    assert_eq!(read, old);
}

#[test]
fn persists_silhouette_curve_in_recipe_round_trip() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch3".into()),
        Vec::new(),
        Vec::new(),
    )
    .expect("valid sketch");
    let curve = curve();
    let updated = sketch
        .with_silhouette_curves(vec![curve.clone()])
        .expect("updated");
    assert_eq!(updated.silhouette_curves().len(), 1);
    assert_eq!(
        updated.silhouette_curves()[0].display_name(),
        "Silhouette Curve1"
    );
    let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
    assert_eq!(restored.silhouette_curves(), &[curve]);
}
