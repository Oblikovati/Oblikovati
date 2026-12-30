// SPDX-License-Identifier: GPL-2.0-only
//! Tests for the links to the edges and vertices of a solid (#4430).
use super::*;
use crate::{
    feature::FeatureId,
    sketch::{PlanarConstraint, SketchConstraintId},
};

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const EDGE: &str = "edge:side";
const VERTEX: &str = "vertex:corner";

fn link(entity: u64, source: SketchProjectionSource) -> SketchGeometryProjection {
    SketchGeometryProjection {
        entity: SketchEntityId(entity),
        points: Vec::new(),
        ground_constraint: (entity == 3).then_some(SketchConstraintId(9)),
        source,
    }
}

/// The line 3 is the edge from (0, 0) to (1, 0), and the point 4 is a vertex.
fn linked() -> DocumentSketches {
    let ids = [1, 2, 3, 4].map(SketchEntityId);
    let mut geometry = Sketch2D::default();
    geometry.add_point(ids[0], [0.0, 0.0]).unwrap();
    geometry.add_point(ids[1], [1.0, 0.0]).unwrap();
    geometry.add_line(ids[2], [ids[0], ids[1]]).unwrap();
    geometry.add_point(ids[3], [5.0, 5.0]).unwrap();
    let points = [ids[0], ids[1]].map(|id| *geometry.point(id).unwrap());
    let ground = PlanarConstraint::Ground {
        points: points.to_vec(),
    };
    geometry
        .add_constraint(SketchConstraintId(9), ground)
        .unwrap();
    let mut sketches = DocumentSketches::default();
    let plane = SketchPlane::xy();
    sketches.add(SKETCH, "Sketch1", plane, geometry).unwrap();
    let feature = FeatureId(0);
    let edge = SketchProjectionSource::SolidEdge {
        feature,
        key: EDGE.into(),
    };
    let vertex = SketchProjectionSource::SolidVertex {
        feature,
        key: VERTEX.into(),
    };
    let links = vec![link(3, edge), link(4, vertex)];
    sketches.append_geometry_projections(SKETCH, links).unwrap();
    sketches
}

fn refresh(sketches: &mut DocumentSketches, edge: Vec<[f64; 3]>, vertex: [f64; 3]) -> usize {
    let planes = BTreeMap::from([(SKETCH, SketchPlane::xy())]);
    let strokes = BTreeMap::from([
        (EDGE.to_owned(), vec![edge]),
        (VERTEX.to_owned(), vec![vec![vertex]]),
    ]);
    let moved = sketches.refresh_solid_projections(&planes, &strokes);
    moved.unwrap()
}

fn place(sketches: &DocumentSketches, point: u64) -> [f64; 2] {
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    geometry.point(SketchEntityId(point)).unwrap().position
}

#[test]
fn a_longer_edge_and_a_moved_vertex_move_their_projections_one_time() {
    let mut sketches = linked();
    assert_eq!(sketches.solid_projection_refs(), [EDGE, VERTEX]);
    assert_eq!(sketches.count_linked_sketches(), 1);
    let edge = vec![[0.0, 0.0, 7.0], [1.0, 0.0, 7.0], [2.0, 0.0, 7.0]];
    assert_eq!(refresh(&mut sketches, edge.clone(), [6.0, 5.0, 7.0]), 2);
    assert_eq!(place(&sketches, 2), [2.0, 0.0]);
    assert_eq!(place(&sketches, 4), [6.0, 5.0]);
    assert_eq!(refresh(&mut sketches, edge, [6.0, 5.0, 7.0]), 0);
}

#[test]
fn an_edge_that_is_away_or_is_now_a_point_keeps_the_line() {
    let mut sketches = linked();
    let upright = vec![[3.0, 3.0, 0.0], [3.0, 3.0, 1.0]];
    assert_eq!(refresh(&mut sketches, upright, [5.0, 5.0, 0.0]), 0);
    let planes = BTreeMap::from([(SKETCH, SketchPlane::xy())]);
    let moved = sketches.refresh_solid_projections(&planes, &BTreeMap::new());
    assert_eq!(moved, Ok(0));
    assert_eq!(place(&sketches, 2), [1.0, 0.0]);
}

#[test]
fn a_closed_curve_gives_its_first_point_one_time() {
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]];
    assert_eq!(fit_places(&square, 16).len(), 4);
    let long: Vec<[f64; 2]> = (0..17).map(|x| [f64::from(x), 0.0]).collect();
    let fit = fit_places(&long, 16);
    assert_eq!((fit.len(), fit[0], fit[15]), (16, long[0], long[16]));
}
