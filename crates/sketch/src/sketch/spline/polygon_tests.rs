// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::SketchKernelService;

const SPLINE: SketchEntityId = SketchEntityId(9);
const OTHER: SketchEntityId = SketchEntityId(10);
const VERTEX_AT: [f64; 2] = [1.0, 1.0];

fn id(value: u64) -> SketchEntityId {
    SketchEntityId(value)
}

fn control_spline(closed: bool) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (value, at) in [(1, [0.0, 0.0]), (2, VERTEX_AT), (3, [2.0, 0.0])] {
        sketch.add_defining_point(id(value), at).unwrap();
    }
    add_control(&mut sketch, SPLINE, closed);
    sketch
}

fn add_control(sketch: &mut Sketch2D, spline: SketchEntityId, closed: bool) {
    let points = vec![id(1), id(2), id(3)];
    let spline = SketchSpline2D::new(spline, points, closed, SketchSplineKind::Control).unwrap();
    sketch.add_spline(spline).unwrap();
}

fn picked_at_vertex(sketch: &Sketch2D) -> usize {
    SketchKernelService::pick_all_near(sketch, VERTEX_AT, 0.1).len()
}

#[test]
fn a_vertex_goes_out_of_view_and_out_of_reach_with_the_polygon() {
    let mut sketch = control_spline(false);
    assert!(sketch.hidden_control_vertices().is_empty());
    assert_eq!(picked_at_vertex(&sketch), 1);
    sketch.set_spline_polygon_visible(SPLINE, false).unwrap();
    assert_eq!(sketch.hidden_control_vertices(), BTreeSet::from([id(2)]));
    assert_eq!(picked_at_vertex(&sketch), 0);
    let end = SketchKernelService::pick_all_near(&sketch, [0.0; 2], 0.1);
    assert_eq!(end[0].entity, id(1));
}

#[test]
fn a_closed_spline_has_no_end_on_its_curve() {
    let mut sketch = control_spline(true);
    sketch.set_spline_polygon_visible(SPLINE, false).unwrap();
    assert_eq!(sketch.hidden_control_vertices().len(), 3);
}

#[test]
fn a_vertex_of_a_second_visible_polygon_stays() {
    let mut sketch = control_spline(false);
    add_control(&mut sketch, OTHER, false);
    sketch.set_spline_polygon_visible(SPLINE, false).unwrap();
    assert!(sketch.hidden_control_vertices().is_empty());
    sketch.set_spline_polygon_visible(OTHER, false).unwrap();
    assert_eq!(sketch.hidden_control_vertices().len(), 1);
}

/// The curve of the three vertices has its highest place at (1, 0.5).
#[test]
fn the_nearer_one_of_a_vertex_and_its_curve_is_first() {
    let mut sketch = control_spline(false);
    let first = |sketch: &Sketch2D, at| {
        let near = SketchKernelService::pick_all_near(sketch, at, 0.6);
        assert_eq!(near.len(), 2, "{near:?}");
        near[0].entity
    };
    assert_eq!(first(&sketch, [1.0, 0.55]), SPLINE);
    assert_eq!(first(&sketch, [1.0, 0.95]), id(2));

    // A line goes through the vertex, thus the vertex is also an end of a curve.
    sketch.add_defining_point(id(4), [1.0, 9.0]).unwrap();
    sketch.add_line(id(5), [id(2), id(4)]).unwrap();
    let near = SketchKernelService::pick_all_near(&sketch, [1.0, 0.55], 0.6);
    assert_eq!(near[0].entity, id(2));
}
