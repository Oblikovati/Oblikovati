// SPDX-License-Identifier: GPL-2.0-only
//! A dimension from a centerline is a linear diameter (#4430).

use super::{SketchConstraintKind, SketchConstraintSlice};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const UPPER: u64 = 5;
const LOWER: u64 = 6;
const LOOSE: u64 = 7;

/// Two parallel lines with 3 cm between them, and a point 1 cm below the lower line.
fn parallel_lines(axes: &[u64]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let points = [
        (1, [0.0, 3.0]),
        (2, [8.0, 3.0]),
        (3, [1.0, 0.0]),
        (4, [6.0, 0.0]),
        (LOOSE, [2.0, -1.0]),
    ];
    for (id, at) in points {
        sketch.add_point(SketchEntityId(id), at).expect("point");
    }
    for (line, ends) in [(UPPER, [1, 2]), (LOWER, [3, 4])] {
        let ends = ends.map(SketchEntityId);
        sketch.add_line(SketchEntityId(line), ends).expect("line");
    }
    for axis in axes {
        let changed = sketch.set_line_centerline(SketchEntityId(*axis), true);
        changed.expect("centerline");
    }
    sketch
}

fn dimension_of(picked: &[u64], axes: &[u64]) -> Value {
    let ids = picked.iter().map(u64::to_string).collect();
    let values = [("entities".to_owned(), PanelValue::Selection(ids))].into();
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let sent = slice.contract_request(0, &values, &parallel_lines(axes));
    sent.expect("a dimension").1
}

/// The end is on the regular line, thus its mirror image is on the other side of the axis.
#[test]
fn a_distance_from_one_centerline_is_twice_as_large() {
    for (picked, axis, ends) in [
        ([UPPER, LOWER], UPPER, [3, UPPER]),
        ([LOWER, UPPER], UPPER, [3, UPPER]),
        ([UPPER, LOWER], LOWER, [1, LOWER]),
    ] {
        let body = dimension_of(&picked, &[axis]);
        assert_eq!(body["linearDiameter"], true, "{picked:?} {body}");
        assert_eq!(body["entities"], json!(ends), "{picked:?}");
        assert_eq!(body["expression"], "6 cm", "{picked:?}");
    }
    let body = dimension_of(&[UPPER, LOOSE], &[UPPER]);
    assert_eq!(body["linearDiameter"], true, "{body}");
    assert_eq!(body["expression"], "8 cm");
}

#[test]
fn regular_lines_and_two_centerlines_keep_their_distance() {
    for axes in [&[][..], &[UPPER, LOWER]] {
        let body = dimension_of(&[UPPER, LOWER], axes);
        assert_ne!(body["linearDiameter"], true, "{axes:?} {body}");
        assert_eq!(body["entities"], json!([1, LOWER]));
        assert_eq!(body["expression"], "3 cm");
    }
    // The size of the centerline itself is not across it.
    assert_ne!(dimension_of(&[UPPER], &[UPPER])["linearDiameter"], true);
}
