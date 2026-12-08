// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;

fn unit_box_faces() -> Vec<SilhouetteFaceInput> {
    let p000 = [-3.0, -2.0, 0.0];
    let p100 = [3.0, -2.0, 0.0];
    let p110 = [3.0, 2.0, 0.0];
    let p010 = [-3.0, 2.0, 0.0];
    let p001 = [-3.0, -2.0, 1.0];
    let p101 = [3.0, -2.0, 1.0];
    let p111 = [3.0, 2.0, 1.0];
    let p011 = [-3.0, 2.0, 1.0];
    vec![
        SilhouetteFaceInput {
            key: vec![1],
            normal: [0.0, 0.0, 1.0],
            segments: vec![[p001, p101], [p101, p111], [p111, p011], [p011, p001]],
        },
        SilhouetteFaceInput {
            key: vec![2],
            normal: [0.0, 0.0, -1.0],
            segments: vec![[p000, p100], [p100, p110], [p110, p010], [p010, p000]],
        },
        SilhouetteFaceInput {
            key: vec![3],
            normal: [1.0, 0.0, 0.0],
            segments: vec![[p100, p110], [p110, p111], [p111, p101], [p101, p100]],
        },
        SilhouetteFaceInput {
            key: vec![4],
            normal: [-1.0, 0.0, 0.0],
            segments: vec![[p000, p010], [p010, p011], [p011, p001], [p001, p000]],
        },
        SilhouetteFaceInput {
            key: vec![5],
            normal: [0.0, 1.0, 0.0],
            segments: vec![[p010, p110], [p110, p111], [p111, p011], [p011, p010]],
        },
        SilhouetteFaceInput {
            key: vec![6],
            normal: [0.0, -1.0, 0.0],
            segments: vec![[p000, p100], [p100, p101], [p101, p001], [p001, p000]],
        },
    ]
}

#[test]
fn computes_box_silhouette_along_z_and_x_axes() {
    let faces = unit_box_faces();
    let z_segs = compute_silhouette_segments(&faces, [0.0, 0.0, 1.0], false, false, &[])
        .expect("z silhouette");
    assert_eq!(z_segs.len(), 4);
    assert!(z_segs.iter().flatten().all(|p| (p[2] - 1.0).abs() < 1e-6));

    let x_segs = compute_silhouette_segments(&faces, [1.0, 0.0, 0.0], false, false, &[])
        .expect("x silhouette");
    assert_eq!(x_segs.len(), 4);
    assert!(x_segs.iter().flatten().all(|p| (p[0] - 3.0).abs() < 1e-6));
}

#[test]
fn exclude_straight_faces_on_box_reports_error() {
    let faces = unit_box_faces();
    let err = compute_silhouette_segments(&faces, [1.0, 0.0, 0.0], true, false, &[])
        .expect_err("expected empty silhouette when straight faces excluded on box");
    assert!(err.contains("no silhouette edges"));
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
    let curve = SpatialSketchSilhouetteCurve {
        id: SketchEntityId(10),
        ordinal: 1,
        body_name: "Solid1".into(),
        direction_label: "Z Axis".into(),
        direction: [0.0, 0.0, 1.0],
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments: vec![[[-3.0, -2.0, 1.0], [3.0, -2.0, 1.0]]],
        construction: false,
    };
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
