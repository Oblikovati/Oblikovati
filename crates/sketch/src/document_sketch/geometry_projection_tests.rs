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
        .refresh_sketch_entity_projections(&BTreeMap::new(), &mut no_new_point)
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
            .refresh_sketch_entity_projections(&BTreeMap::new(), &mut no_new_point)
            .unwrap(),
        0
    );
}

/// A line and a circle never need a new point.
fn no_new_point() -> Result<SketchEntityId, oblikovati_foundation::RecipeIdError> {
    Err(oblikovati_foundation::RecipeIdError::Exhausted)
}

/// A grounded line that is the projection of an origin axis.
fn projected_axis() -> (DocumentSketches, DocumentSketchId, SketchEntityId) {
    let (id, line) = (DocumentSketchId(1), SketchEntityId(3));
    let ends = [SketchEntityId(1), SketchEntityId(2)];
    let mut geometry = Sketch2D::default();
    geometry.add_point(ends[0], [0.0, 0.0]).unwrap();
    geometry.add_point(ends[1], [2.0, 0.0]).unwrap();
    geometry.add_line(line, ends).unwrap();
    let points = ends.map(|end| *geometry.point(end).unwrap()).to_vec();
    let ground = SketchConstraintId(100);
    let relation = crate::sketch::PlanarConstraint::Ground { points };
    geometry.add_constraint(ground, relation).unwrap();
    let mut sketches = DocumentSketches::default();
    let plane = SketchPlane::xy();
    sketches.add(id, "Sketch1", plane, geometry).unwrap();
    let record = SketchGeometryProjection {
        entity: line,
        points: ends.to_vec(),
        ground_constraint: Some(ground),
        source: SketchProjectionSource::OriginAxis(WorkAxisReference::OriginZ),
    };
    sketches
        .append_geometry_projections(id, vec![record])
        .unwrap();
    (sketches, id, line)
}

fn free_directions(sketches: &DocumentSketches, id: DocumentSketchId) -> usize {
    let placed = sketches.get(id).unwrap();
    let parameters = crate::parameter::ParameterCollection::new(Default::default());
    let structure = placed.structure_of(placed.geometry(), &parameters, 1e-9);
    structure.unwrap().degrees_of_freedom
}

/// Scenario project-geometry-15: the line keeps its place and its link, and it needs 4 dimensions.
#[test]
fn a_new_axis_source_releases_the_ground_of_the_projected_line() {
    let (mut sketches, id, line) = projected_axis();
    assert_eq!(free_directions(&sketches, id), 0);
    let same = SketchProjectionSource::OriginAxis(WorkAxisReference::OriginZ);
    assert_eq!(
        sketches.replace_geometry_projection_source(id, line, same),
        Ok(true)
    );
    assert_eq!(free_directions(&sketches, id), 0, "the same source");
    assert_eq!(
        sketches.replace_geometry_projection_source_ref(id, line, "Y Axis"),
        Ok(true)
    );
    assert_eq!(free_directions(&sketches, id), 4);
    let placed = sketches.get(id).unwrap();
    assert_eq!(placed.geometry_projections()[0].entity, line);
    let end = placed.geometry().point(SketchEntityId(2)).unwrap();
    assert_eq!(end.position, [2.0, 0.0]);
}

#[test]
fn a_sketch_entity_source_keeps_the_ground_because_a_refresh_moves_the_line() {
    let (mut sketches, id, line) = projected_axis();
    let source = "sketch:2:entity:7";
    let replaced = sketches.replace_geometry_projection_source_ref(id, line, source);
    assert_eq!(replaced, Ok(true));
    assert_eq!(free_directions(&sketches, id), 0);
}

#[test]
fn a_link_breaks_after_the_user_deleted_its_ground() {
    let (mut sketches, id, line) = projected_axis();
    let mut geometry = sketches.get(id).unwrap().geometry().clone();
    let ground = SketchConstraintId(100);
    geometry.remove_geometric_constraint(ground).unwrap();
    sketches.replace_geometry(id, geometry).unwrap();
    assert_eq!(sketches.break_geometry_projection_link(id, line), Ok(true));
    assert_eq!(free_directions(&sketches, id), 4);
}
