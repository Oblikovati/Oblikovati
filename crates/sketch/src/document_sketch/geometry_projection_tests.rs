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
