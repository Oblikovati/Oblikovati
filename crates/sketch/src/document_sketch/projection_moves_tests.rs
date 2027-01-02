// SPDX-License-Identifier: GPL-2.0-only
//! The projections of curves follow their source sketch.

use super::super::{
    DocumentSketchId, DocumentSketches, SketchGeometryProjection, SketchProjectionSource,
};
use super::*;
use crate::sketch::{SketchEllipse2D, SketchPlane, SketchSplineKind};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeMap;

const SOURCE: DocumentSketchId = DocumentSketchId(1);
const TARGET: DocumentSketchId = DocumentSketchId(2);
const CURVE: SketchEntityId = SketchEntityId(9);
const COPY: SketchEntityId = SketchEntityId(29);
const GROUND: SketchConstraintId = SketchConstraintId(40);

fn tilted(degrees: f64) -> SketchPlane {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let rule = Default::default();
    SketchPlane::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, cos, sin], rule).unwrap()
}

fn with_points(first: u64, places: &[Place]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, place) in (first..).zip(places) {
        sketch
            .add_defining_point(SketchEntityId(id), *place)
            .unwrap();
    }
    sketch
}

fn circle(first: u64, id: SketchEntityId, center: Place, radius: f64) -> Sketch2D {
    let mut sketch = with_points(first, &[center]);
    sketch
        .add_circle(id, SketchEntityId(first), radius)
        .unwrap();
    sketch
}

fn ellipse(first: u64, id: SketchEntityId, axis: Place, radii: Place) -> Sketch2D {
    let mut sketch = with_points(first, &[[0.0, 0.0]]);
    let shape = SketchEllipse2D::new(id, SketchEntityId(first), axis, radii).unwrap();
    sketch.add_ellipse(shape).unwrap();
    sketch
}

fn spline(first: u64, id: SketchEntityId, places: &[Place]) -> Sketch2D {
    let mut sketch = with_points(first, places);
    let ids = (first..).take(places.len()).map(SketchEntityId).collect();
    let shape = SketchSpline2D::new(id, ids, false, SketchSplineKind::Control).unwrap();
    sketch.add_spline(shape).unwrap();
    sketch
}

/// Two sketches; the entity `COPY` of the second one is the held projection of `CURVE`.
fn linked(source: Sketch2D, mut target: Sketch2D) -> DocumentSketches {
    let points: Vec<_> = target.points().iter().map(|point| point.id).collect();
    hold_points(&mut target, &points, None).unwrap();
    let held = target.points().to_vec();
    let relation = PlanarConstraint::Ground { points: held };
    target.add_constraint(GROUND, relation).unwrap();
    let mut sketches = DocumentSketches::default();
    let plane = SketchPlane::xy();
    sketches.add(SOURCE, "Sketch1", plane, source).unwrap();
    sketches.add(TARGET, "Sketch2", plane, target).unwrap();
    let record = SketchGeometryProjection {
        entity: COPY,
        points,
        ground_constraint: Some(GROUND),
        source: SketchProjectionSource::SketchEntity {
            sketch: SOURCE,
            entity: CURVE,
        },
    };
    sketches
        .set_geometry_projections(TARGET, vec![record])
        .unwrap();
    sketches
}

/// Refresh with a tilt of the target plane; a second refresh must change nothing.
fn refresh(sketches: &mut DocumentSketches, degrees: f64) -> usize {
    let planes = BTreeMap::from([(TARGET, tilted(degrees))]);
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let mut reserve = || ids.allocate().map(SketchEntityId);
    let changed = sketches.refresh_sketch_entity_projections(&planes, &mut reserve);
    let again = sketches.refresh_sketch_entity_projections(&planes, &mut reserve);
    assert_eq!(again, Ok(0), "the second refresh");
    changed.unwrap()
}

fn target(sketches: &DocumentSketches) -> &Sketch2D {
    sketches.get(TARGET).unwrap().geometry()
}

fn near(a: Place, b: Place) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-12
}

#[test]
fn an_ellipse_follows_the_radii_and_the_turn_of_its_source() {
    let source = ellipse(1, CURVE, [0.0, 1.0], [3.0, 1.0]);
    let mut sketches = linked(source, ellipse(21, COPY, [1.0, 0.0], [2.0, 1.0]));
    assert_eq!(refresh(&mut sketches, 0.0), 1);
    let shape = *target(&sketches).ellipse(COPY).unwrap();
    assert!(near(shape.radii(), [3.0, 1.0]), "{shape:?}");
    assert!(shape.major_axis()[0].abs() < 1e-12, "{shape:?}");
}

#[test]
fn a_projected_circle_on_an_oblique_plane_follows_its_source_as_an_ellipse() {
    let source = circle(1, CURVE, [1.0, 2.0], 4.0);
    let mut sketches = linked(source, ellipse(21, COPY, [1.0, 0.0], [2.0, 1.0]));
    assert_eq!(refresh(&mut sketches, 60.0), 1);
    let shape = *target(&sketches).ellipse(COPY).unwrap();
    assert!(near(shape.radii(), [4.0, 2.0]), "{shape:?}");
    let center = target(&sketches).point(shape.center()).unwrap();
    assert!(near(center.position, [1.0, 1.0]), "{center:?}");
}

#[test]
fn a_projected_circle_becomes_an_ellipse_when_its_plane_tilts() {
    let source = circle(1, CURVE, [1.0, 2.0], 4.0);
    let mut sketches = linked(source, circle(21, COPY, [1.0, 2.0], 4.0));
    assert_eq!(refresh(&mut sketches, 60.0), 1);
    let sketch = target(&sketches);
    assert!(sketch.circle(COPY).is_err());
    assert!(near(sketch.ellipse(COPY).unwrap().radii(), [4.0, 2.0]));
    assert!(sketch.constraints().iter().any(|row| row.id == GROUND));
    // Back on a parallel plane, the ellipse has two equal radii.
    assert_eq!(refresh(&mut sketches, 0.0), 1);
    let back = *target(&sketches).ellipse(COPY).unwrap();
    assert!(near(back.radii(), [4.0, 4.0]), "{back:?}");
}

#[test]
fn a_circle_with_a_size_of_the_user_stays_a_circle() {
    let source = circle(1, CURVE, [1.0, 2.0], 4.0);
    let mut copy = circle(21, COPY, [1.0, 2.0], 4.0);
    let relation = PlanarConstraint::Diameter {
        curve: COPY,
        parameter: 5,
    };
    copy.add_constraint(SketchConstraintId(41), relation)
        .unwrap();
    let mut sketches = linked(source, copy);
    assert_eq!(refresh(&mut sketches, 60.0), 0);
    assert!(target(&sketches).circle(COPY).is_ok());
}

fn copied_places(sketches: &DocumentSketches) -> Vec<Place> {
    let sketch = target(sketches);
    let points = sketch.spline(COPY).unwrap().points().iter();
    points
        .map(|id| sketch.point(*id).unwrap().position)
        .collect()
}

#[test]
fn a_spline_follows_the_moved_points_of_its_source() {
    let places = [[0.0, 0.0], [1.0, 4.0], [3.0, 0.0]];
    let old = [[0.0, 0.0], [1.0, 1.0], [3.0, 0.0]];
    let mut sketches = linked(spline(1, CURVE, &places), spline(21, COPY, &old));
    assert_eq!(refresh(&mut sketches, 60.0), 1);
    assert!(near(copied_places(&sketches)[1], [1.0, 2.0]));
}

#[test]
fn a_spline_gets_and_loses_points_with_its_source() {
    let four = [[0.0, 0.0], [1.0, 1.0], [2.0, 1.0], [3.0, 0.0]];
    let three = [four[0], [1.5, 2.0], four[3]];
    for (new, old) in [(&four[..], &three[..]), (&three[..], &four[..])] {
        let mut sketches = linked(spline(1, CURVE, new), spline(21, COPY, old));
        let ends = |sketches: &DocumentSketches| {
            let points = target(sketches).spline(COPY).unwrap().points().to_vec();
            (points[0], points[points.len() - 1])
        };
        let before = ends(&sketches);
        assert_eq!(refresh(&mut sketches, 0.0), 1);
        assert_eq!(copied_places(&sketches), new);
        assert_eq!(ends(&sketches), before, "the ends keep their identity");
        let sketch = target(&sketches);
        assert_eq!(sketch.points().len(), new.len(), "no loose point stays");
        let record = &sketches.get(TARGET).unwrap().geometry_projections()[0];
        assert_eq!(record.points, sketch.spline(COPY).unwrap().points());
    }
}
