// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{document_sketch::SketchGeometryProjection, sketch::SketchPlane};

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const REQUEST: &str = "{\"faceRef\":\"all\"}";

fn segment(x: f64) -> PlanarCurve {
    PlanarCurve::Segment {
        start: [x, 0.0],
        end: [x, 2.0],
    }
}

/// A sketch with two silhouette lines, at X = 0 and X = 1.
fn linked() -> DocumentSketches {
    let mut geometry = Sketch2D::default();
    for (id, place) in [
        (1, [0.0, 0.0]),
        (2, [0.0, 2.0]),
        (3, [1.0, 0.0]),
        (4, [1.0, 2.0]),
    ] {
        geometry
            .add_defining_point(SketchEntityId(id), place)
            .unwrap();
    }
    for (line, ends) in [(5, [1, 2]), (6, [3, 4])] {
        geometry
            .add_line(SketchEntityId(line), ends.map(SketchEntityId))
            .unwrap();
    }
    let link = |(index, entity, ends): (u32, u64, [u64; 2])| SketchGeometryProjection {
        entity: SketchEntityId(entity),
        points: ends.map(SketchEntityId).to_vec(),
        ground_constraint: None,
        source: SketchProjectionSource::Silhouette {
            request: REQUEST.into(),
            index,
            count: 2,
        },
    };
    let mut sketches = DocumentSketches::default();
    sketches
        .add(SKETCH, "Outline", SketchPlane::xy(), geometry)
        .unwrap();
    let links = [(0, 5, [1, 2]), (1, 6, [3, 4])].map(link).to_vec();
    sketches.append_geometry_projections(SKETCH, links).unwrap();
    sketches
}

fn follow(sketches: &mut DocumentSketches, outline: &[PlanarCurve]) -> Result<usize, SketchError> {
    let mut reserve = || Ok(SketchEntityId(99));
    sketches.follow_silhouette(SKETCH, REQUEST, outline, &mut reserve)
}

fn x_of(sketches: &DocumentSketches, point: u64) -> f64 {
    let sketch = sketches.get(SKETCH).unwrap();
    sketch
        .geometry()
        .point(SketchEntityId(point))
        .unwrap()
        .position[0]
}

#[test]
fn the_silhouette_moves_to_the_current_outline() {
    let mut sketches = linked();
    assert_eq!(
        sketches.get(SKETCH).unwrap().silhouette_requests(),
        [REQUEST]
    );
    assert_eq!(follow(&mut sketches, &[segment(0.0), segment(1.0)]), Ok(0));
    assert_eq!(follow(&mut sketches, &[segment(0.0), segment(3.0)]), Ok(1));
    assert_eq!((x_of(&sketches, 1), x_of(&sketches, 4)), (0.0, 3.0));
}

#[test]
fn a_different_outline_is_an_error_with_the_cause() {
    let mut sketches = linked();
    let fewer = follow(&mut sketches, &[segment(4.0)])
        .unwrap_err()
        .to_string();
    assert!(fewer.contains("1 curves, expected 2"), "{fewer}");
    let turn = [0.0, std::f64::consts::TAU];
    let circle = PlanarCurve::from_conic([0.0; 2], [1.0, 0.0], [0.0, 1.0], turn, 1e-7); // tol:geometric
    let other = follow(&mut sketches, &[circle, segment(4.0)])
        .unwrap_err()
        .to_string();
    assert!(other.contains("no curve like entity 5"), "{other}");
    assert_eq!(x_of(&sketches, 4), 1.0, "the old curves stay");
}

#[test]
fn a_deleted_curve_does_not_come_back() {
    let mut sketches = linked();
    let mut geometry = sketches.get(SKETCH).unwrap().geometry().clone();
    geometry.delete_entities(&[SketchEntityId(5)]).unwrap();
    sketches.replace_geometry(SKETCH, geometry).unwrap();
    assert_eq!(follow(&mut sketches, &[segment(7.0), segment(3.0)]), Ok(1));
    assert_eq!(x_of(&sketches, 4), 3.0);
}
