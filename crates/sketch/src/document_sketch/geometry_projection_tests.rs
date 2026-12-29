// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for associative 2D sketch geometry projection records.

use super::*;
use crate::sketch::{Sketch2D, SketchPlane};

#[test]
fn replace_geometry_projection_source_updates_existing_and_returns_false_when_missing() {
    let mut sketches = DocumentSketches::default();
    let id = DocumentSketchId(1);
    sketches
        .add(id, "Sketch1", SketchPlane::xy(), Sketch2D::default())
        .unwrap();
    let entity = SketchEntityId(10);
    sketches
        .append_geometry_projections(
            id,
            vec![SketchGeometryProjection {
                entity,
                points: Vec::new(),
                ground_constraint: None,
                source: SketchProjectionSource::OriginAxis(WorkAxisReference::OriginZ),
            }],
        )
        .unwrap();

    assert!(
        sketches
            .replace_geometry_projection_source(
                id,
                entity,
                SketchProjectionSource::OriginAxis(WorkAxisReference::OriginY),
            )
            .unwrap()
    );
    assert_eq!(
        sketches.get(id).unwrap().geometry_projections()[0].source,
        SketchProjectionSource::OriginAxis(WorkAxisReference::OriginY)
    );
    assert!(
        !sketches
            .replace_geometry_projection_source(
                id,
                SketchEntityId(999),
                SketchProjectionSource::OriginCenterPoint,
            )
            .unwrap()
    );
    assert!(
        sketches
            .replace_geometry_projection_source_ref(id, entity, "sketch:2:entity:7")
            .unwrap()
    );
    assert_eq!(
        sketches.get(id).unwrap().geometry_projections()[0].source,
        SketchProjectionSource::SketchEntity {
            sketch: DocumentSketchId(2),
            entity: SketchEntityId(7),
        }
    );
    assert!(
        sketches
            .replace_geometry_projection_source_ref(id, entity, "bogus")
            .is_err()
    );
}

#[test]
fn refresh_sketch_entity_projections_updates_projected_line_and_circle_from_source() {
    use crate::sketch::PlanarConstraint;
    use std::collections::BTreeMap;

    let mut sketches = DocumentSketches::default();
    let src_id = DocumentSketchId(1);
    let dst_id = DocumentSketchId(2);

    let mut src = Sketch2D::default();
    src.add_point(SketchEntityId(1), [0.0, 0.0]).unwrap();
    src.add_point(SketchEntityId(2), [2.0, 0.0]).unwrap();
    src.add_line(SketchEntityId(3), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    src.add_point(SketchEntityId(4), [1.0, 1.0]).unwrap();
    src.add_circle(SketchEntityId(5), SketchEntityId(4), 1.5)
        .unwrap();
    sketches
        .add(src_id, "Sketch1", SketchPlane::yz(), src)
        .unwrap();

    let mut dst = Sketch2D::default();
    dst.add_point(SketchEntityId(11), [0.0, 0.0]).unwrap();
    dst.add_point(SketchEntityId(12), [1.0, 0.0]).unwrap();
    dst.add_line(SketchEntityId(13), [SketchEntityId(11), SketchEntityId(12)])
        .unwrap();
    let p11 = *dst.point(SketchEntityId(11)).unwrap();
    let p12 = *dst.point(SketchEntityId(12)).unwrap();
    dst.add_constraint(
        SketchConstraintId(100),
        PlanarConstraint::Ground {
            points: vec![p11, p12],
        },
    )
    .unwrap();
    dst.add_point(SketchEntityId(14), [0.0, 0.0]).unwrap();
    dst.add_circle(SketchEntityId(15), SketchEntityId(14), 0.5)
        .unwrap();
    dst.add_constraint(
        SketchConstraintId(101),
        PlanarConstraint::FixCircle {
            circle: SketchEntityId(15),
            center: [0.0, 0.0],
            radius: 0.5,
        },
    )
    .unwrap();
    sketches
        .add(dst_id, "Sketch2", SketchPlane::yz(), dst)
        .unwrap();
    sketches
        .append_geometry_projections(
            dst_id,
            vec![
                SketchGeometryProjection {
                    entity: SketchEntityId(13),
                    points: vec![SketchEntityId(11), SketchEntityId(12)],
                    ground_constraint: Some(SketchConstraintId(100)),
                    source: SketchProjectionSource::SketchEntity {
                        sketch: src_id,
                        entity: SketchEntityId(3),
                    },
                },
                SketchGeometryProjection {
                    entity: SketchEntityId(15),
                    points: vec![SketchEntityId(14)],
                    ground_constraint: Some(SketchConstraintId(101)),
                    source: SketchProjectionSource::SketchEntity {
                        sketch: src_id,
                        entity: SketchEntityId(5),
                    },
                },
            ],
        )
        .unwrap();

    let updated = sketches
        .refresh_sketch_entity_projections(&BTreeMap::new())
        .unwrap();
    assert_eq!(updated, 2);
    let updated_dst = sketches.get(dst_id).unwrap().geometry();
    assert_eq!(
        updated_dst.point(SketchEntityId(12)).unwrap().position,
        [2.0, 0.0]
    );
    assert_eq!(
        updated_dst.point(SketchEntityId(14)).unwrap().position,
        [1.0, 1.0]
    );
    assert!((updated_dst.circle(SketchEntityId(15)).unwrap().radius - 1.5).abs() < 1e-9);
    // Second refresh is a no-op because coordinates already match.
    assert_eq!(
        sketches
            .refresh_sketch_entity_projections(&BTreeMap::new())
            .unwrap(),
        0
    );
}
