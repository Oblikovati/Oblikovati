// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `SpatialSketch::preview_dimension_for_entities` and work-plane planar picking.

use super::*;
use crate::{
    SketchPlaneLookupError,
    document_sketch::{DocumentSketches, SketchPlaneResolver},
    feature::FeatureId,
    sketch::{Sketch2D, SketchPlane},
    spatial_sketch::{SpatialSketchPoint, SpatialSketchRecipe},
};
use oblikovati_foundation::DocumentSketchId;

pub(in crate::spatial_sketch) fn sample_sketch() -> SpatialSketch {
    let recipe = SpatialSketchRecipe {
        id: DocumentSketchId(1),
        name: Some("3D Sketch1".into()),
        points: vec![
            SpatialSketchPoint {
                id: SketchEntityId(1),
                position: [0.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(2),
                position: [3.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(3),
                position: [3.0, 4.0, 0.0],
            },
        ],
        lines: vec![
            SpatialSketchLine {
                id: SketchEntityId(10),
                endpoints: [SketchEntityId(1), SketchEntityId(2)],
                construction: false,
            },
            SpatialSketchLine {
                id: SketchEntityId(11),
                endpoints: [SketchEntityId(2), SketchEntityId(3)],
                construction: false,
            },
        ],
        ..Default::default()
    };
    SpatialSketch::from_recipe(&recipe).expect("valid spatial sketch")
}

#[test]
fn previews_line_length_two_line_angle_and_point_distance() {
    let sketch = sample_sketch();
    let (name, is_angle, expr, unit) = sketch.preview_dimension_for_entities(&[10]).expect("line");
    assert_eq!(
        (name.as_str(), is_angle, expr.as_str(), unit),
        ("d0", false, "30.000000 mm", "mm")
    );

    let (name, is_angle, expr, unit) = sketch
        .preview_dimension_for_entities(&[10, 11])
        .expect("angle");
    assert_eq!(
        (name.as_str(), is_angle, expr.as_str(), unit),
        ("d0", true, "90.00 deg", "deg")
    );

    let (_, is_angle, expr, unit) = sketch
        .preview_dimension_for_entities(&[1, 3])
        .expect("point distance");
    assert_eq!(
        (is_angle, expr.as_str(), unit),
        (false, "50.000000 mm", "mm")
    );
}

struct StubPlaneResolver {
    feature: FeatureId,
    plane: SketchPlane,
}

impl SketchPlaneResolver for StubPlaneResolver {
    fn resolve_plane(&self, feature: FeatureId) -> Result<SketchPlane, SketchPlaneLookupError> {
        (feature == self.feature)
            .then_some(self.plane)
            .ok_or(SketchPlaneLookupError::Unavailable {
                feature,
                expected: "work plane",
            })
    }
}

#[test]
fn visible_planar_curves_with_planes_at_resolves_custom_work_plane() {
    let mut geometry = Sketch2D::default();
    let (p0, p1, line_id) = (SketchEntityId(1), SketchEntityId(2), SketchEntityId(3));
    geometry.add_point(p0, [0.0, 0.0]).expect("p0");
    geometry.add_point(p1, [4.0, 0.0]).expect("p1");
    geometry.add_line(line_id, [p0, p1]).expect("line");

    let mut sketches = DocumentSketches::default();
    let feature = FeatureId(42);
    sketches
        .add_on_work_plane(DocumentSketchId(7), "WorkPlaneSketch", feature, geometry)
        .expect("add sketch on work plane");

    let resolver = StubPlaneResolver {
        feature,
        plane: SketchPlane::xy(),
    };
    let ray = [[2.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    let hits = sketches.visible_planar_curves_with_planes_at(ray, Some(&resolver), |at| {
        let d = crate::vec3::dist(at, [2.0, 0.0, 0.0]);
        (d < 0.05).then_some(d)
    });
    assert_eq!(
        hits,
        vec![(DocumentSketchId(7), "WorkPlaneSketch".into(), line_id.0)]
    );
    let point_hits = sketches.visible_planar_points_at(Some(&resolver), |at| {
        let d = crate::vec3::dist(at, [4.0, 0.0, 0.0]);
        (d < 0.05).then_some(d)
    });
    assert_eq!(
        point_hits,
        vec![(
            DocumentSketchId(7),
            "WorkPlaneSketch".into(),
            p1.0,
            [4.0, 0.0, 0.0]
        )]
    );
}
