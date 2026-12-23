// SPDX-License-Identifier: GPL-2.0-only
//! One sketch with an entity of each shape, for the tests of relations and dimensions (#4308).

use crate::sketch::{Sketch2D, SketchEntityId as Id, SketchOffsetSpline2D};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

pub(crate) const FLAT_LINE: u64 = 3;
pub(crate) const UPPER_LINE: u64 = 6;
pub(crate) const STEEP_LINE: u64 = 9;
pub(crate) const CIRCLE: u64 = 11;
pub(crate) const BIG_CIRCLE: u64 = 13;
pub(crate) const ARC: u64 = 17;
pub(crate) const ELLIPSE: u64 = 19;
pub(crate) const OTHER_ELLIPSE: u64 = 21;
pub(crate) const FREE_POINT: u64 = 22;
pub(crate) const SPLINE: u64 = 27;
pub(crate) const SPLINE_LINE: u64 = 29;
pub(crate) const OFFSET_SPLINE: u64 = 30;

const POINTS: [(u64, [f64; 2]); 18] = [
    (1, [0.0, 0.0]),
    (2, [4.0, 0.2]),
    (4, [0.0, 2.0]),
    (5, [3.8, 2.5]),
    (7, [7.0, 0.0]),
    (8, [7.2, 3.0]),
    (10, [12.0, 0.0]),
    (12, [16.0, 0.5]),
    (14, [0.0, 8.0]),
    (15, [2.0, 8.0]),
    (16, [0.0, 10.0]),
    (18, [10.0, 8.0]),
    (20, [18.0, 8.0]),
    (FREE_POINT, [2.0, 1.5]),
    (23, [0.0, -5.0]),
    (24, [1.0, -4.0]),
    (25, [2.0, -6.0]),
    (26, [4.0, -5.0]),
];

/// The named entities at positions where no relation of the tests is true yet.
pub(crate) fn sketch_of_each_shape() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in POINTS {
        sketch.add_defining_point(Id(id), at).expect("point");
    }
    sketch
        .add_defining_point(Id(28), [6.0, -5.5])
        .expect("point");
    for (line, ends) in [
        (FLAT_LINE, [1, 2]),
        (UPPER_LINE, [4, 5]),
        (STEEP_LINE, [7, 8]),
        (SPLINE_LINE, [26, 28]),
    ] {
        sketch.add_line(Id(line), ends.map(Id)).expect("line");
    }
    add_curves(&mut sketch);
    sketch
}

fn add_curves(sketch: &mut Sketch2D) {
    sketch.add_circle(Id(CIRCLE), Id(10), 1.0).expect("circle");
    sketch
        .add_circle(Id(BIG_CIRCLE), Id(12), 1.5)
        .expect("circle");
    let ends = [Id(15), Id(16)];
    sketch.add_arc(Id(ARC), Id(14), ends, true).expect("arc");
    let tilted = [0.1_f64.cos(), 0.1_f64.sin()];
    sketch
        .add_ellipse_raw(ELLIPSE, Id(18), tilted, [3.0, 1.0])
        .expect("ellipse");
    let steep = [0.4_f64.cos(), 0.4_f64.sin()];
    sketch
        .add_ellipse_raw(OTHER_ELLIPSE, Id(20), steep, [2.0, 1.0])
        .expect("ellipse");
    let vertices = [23, 24, 25, 26].map(Id).to_vec();
    sketch
        .add_control_spline(SPLINE, vertices, false)
        .expect("spline");
    let offset = SketchOffsetSpline2D::new(Id(OFFSET_SPLINE), Id(SPLINE), 0.5).expect("offset");
    sketch.add_offset_spline(offset).expect("offset spline");
}

pub(crate) fn no_parameters() -> ParameterSheet {
    ParameterSheet::new(UnitsOfMeasure::default())
}

/// The sketch after the solver made all its relations true.
pub(crate) fn solved(sketch: &Sketch2D, parameters: &ParameterSheet) -> Sketch2D {
    let outcome = sketch
        .solve(parameters, SolveOptions::default(), || false)
        .expect("solve");
    assert_eq!(outcome.numerical().termination, SolveTermination::Converged);
    outcome.into_candidate()
}
