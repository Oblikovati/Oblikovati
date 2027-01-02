// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn chain(sketch: &mut Sketch2D, first_id: u64, corners: &[[f64; 2]]) {
    let points: Vec<SketchEntityId> = (0..corners.len() as u64)
        .map(|offset| SketchEntityId(first_id + offset))
        .collect();
    for (id, corner) in points.iter().zip(corners) {
        sketch.add_point(*id, *corner).unwrap();
    }
    for index in 0..points.len() {
        let line = SketchEntityId(first_id + 100 + index as u64);
        sketch
            .add_line(line, [points[index], points[(index + 1) % points.len()]])
            .unwrap();
    }
}
fn region_at(sketch: &Sketch2D, at: [f64; 2]) -> Option<SketchRegionMeasure> {
    let pick = sketch_region_pick_near_excluding(sketch, at, 0.05, &[]).unwrap();
    pick.map(|pick| pick.measure)
}
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{actual}: expected {expected}"
    );
}
#[test]
fn a_closed_triangle_reports_its_area_perimeter_and_centroid() {
    let mut sketch = Sketch2D::default();
    chain(&mut sketch, 1, &[[0., 0.], [3., 0.], [0., 4.]]);
    let region = region_at(&sketch, [1., 1.]).unwrap();
    close(region.area, 6.);
    close(region.perimeter, 12.);
    close(region.centroid[0], 1.);
    close(region.centroid[1], 4. / 3.);
}
#[test]
fn an_open_chain_bounds_nothing_and_an_outside_point_finds_nothing() {
    let mut sketch = Sketch2D::default();
    let points = [1, 2, 3].map(SketchEntityId);
    for (id, at) in points.iter().zip([[0., 0.], [3., 0.], [0., 4.]]) {
        sketch.add_point(*id, at).unwrap();
    }
    sketch
        .add_line(SketchEntityId(10), [points[0], points[1]])
        .unwrap();
    sketch
        .add_line(SketchEntityId(11), [points[1], points[2]])
        .unwrap();
    assert_eq!(region_at(&sketch, [1., 1.]), None);
    chain(&mut sketch, 100, &[[20., 20.], [21., 20.], [21., 21.]]);
    assert_eq!(region_at(&sketch, [0., 50.]), None);
}
#[test]
fn a_nested_loop_is_its_own_region_and_the_ring_excludes_it() {
    let mut sketch = Sketch2D::default();
    chain(&mut sketch, 1, &[[0., 0.], [6., 0.], [6., 6.], [0., 6.]]);
    chain(&mut sketch, 20, &[[2., 2.], [4., 2.], [4., 4.], [2., 4.]]);
    close(region_at(&sketch, [3., 3.]).unwrap().area, 4.);
    let ring = region_at(&sketch, [1., 1.]).unwrap();
    close(ring.area, 32.);
    close(ring.perimeter, 32.);
}
#[test]
fn a_closed_circle_reports_area_perimeter_centroid_and_inertia() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    sketch.add_point(center, [-12.956, 3.506]).unwrap();
    sketch.add_circle(SketchEntityId(2), center, 4.0).unwrap();
    let pick = sketch_region_pick_near_excluding(&sketch, [-12.956, 3.506], 0.05, &[])
        .unwrap()
        .expect("circle region pick");
    let pi = std::f64::consts::PI;
    assert!((pick.measure.area - pi * 16.0).abs() < 1e-6);
    assert!((pick.measure.perimeter - 2.0 * pi * 4.0).abs() < 1e-6);
    assert!((pick.measure.centroid[0] - (-12.956)).abs() < 1e-6);
    assert!((pick.measure.centroid[1] - 3.506).abs() < 1e-6);
    let expected_i = pi * 4.0_f64.powi(4) / 4.0;
    assert!(
        (pick.inertia[0] - expected_i).abs() < 1e-4,
        "ixx={}",
        pick.inertia[0]
    );
    assert!(
        (pick.inertia[1] - expected_i).abs() < 1e-4,
        "iyy={}",
        pick.inertia[1]
    );
}

#[test]
fn an_open_line_does_not_remove_the_closed_rectangle_profile() {
    let cases = [
        ("loose outside", [[7.0, 1.0], [9.0, 2.0]]),
        ("from corner to outside", [[5.0, 3.0], [7.0, 4.0]]),
        ("from edge to outside", [[5.0, 2.0], [7.0, 2.0]]),
        ("from edge to inside", [[1.0, 2.0], [3.0, 2.0]]),
        ("completely inside", [[2.0, 2.0], [3.0, 2.5]]),
        ("crossing one edge", [[4.0, 2.0], [7.0, 2.0]]),
    ];
    for (label, [a, b]) in cases {
        let mut sketch = Sketch2D::default();
        chain(&mut sketch, 1, &[[1., 1.], [5., 1.], [5., 3.], [1., 3.]]);
        let (pa, pb, line) = (SketchEntityId(50), SketchEntityId(51), SketchEntityId(150));
        sketch.add_point(pa, a).unwrap();
        sketch.add_point(pb, b).unwrap();
        sketch.add_line(line, [pa, pb]).unwrap();
        let region = region_at(&sketch, [1.5, 1.5])
            .unwrap_or_else(|| panic!("{label}: closed rectangle profile was lost"));
        close(region.area, 8.0);
        close(region.perimeter, 12.0);
        close(region.centroid[0], 3.0);
        close(region.centroid[1], 2.0);
    }
}
