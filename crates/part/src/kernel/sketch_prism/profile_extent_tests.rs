// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_sketch::SketchKernelService;

#[test]
fn native_bounds_use_arc_span_instead_of_the_full_carrier() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [1000., 0.]).unwrap();
    sketch
        .add_point(
            SketchEntityId(3),
            [1000. * 0.001_f64.cos(), 1000. * 0.001_f64.sin()],
        )
        .unwrap();
    sketch
        .add_circle(SketchEntityId(10), SketchEntityId(1), 1000.)
        .unwrap();
    sketch
        .add_arc(
            SketchEntityId(11),
            SketchEntityId(1),
            [SketchEntityId(2), SketchEntityId(3)],
            true,
        )
        .unwrap();
    let mut full = BoundingBox2::default();
    let (fmin, fmax) = SketchKernelService::curve_bounds_2d(&sketch, SketchEntityId(10)).unwrap();
    full.add_point(Point2::new(fmin[0], fmin[1]));
    full.add_point(Point2::new(fmax[0], fmax[1]));
    let mut short = BoundingBox2::default();
    let (smin, smax) = SketchKernelService::curve_bounds_2d(&sketch, SketchEntityId(11)).unwrap();
    short.add_point(Point2::new(smin[0], smin[1]));
    short.add_point(Point2::new(smax[0], smax[1]));
    let full = finish_bounds(&full).unwrap();
    let short = finish_bounds(&short).unwrap();
    assert!(full.diagonal > 2000.);
    assert!(short.diagonal < 2.);
}

#[test]
fn empty_and_missing_curve_extents_are_refused() {
    assert!(finish_bounds(&BoundingBox2::default()).is_err());
    let sketch = Sketch2D::default();
    assert!(SketchKernelService::curve_bounds_2d(&sketch, SketchEntityId(99)).is_err());
}
