// SPDX-License-Identifier: GPL-2.0-only
//! The unit and the constraints of a drawing file (#4430).

use super::{DrawingCurve, has_constraints, read_curves, read_unit};

fn drawing(unit: &str) -> Vec<u8> {
    let header = format!("9\n$INSUNITS\n70\n{unit}\n");
    format!("{header}0\nLINE\n10\n1\n20\n2\n11\n3\n21\n4\n0\nEOF\n").into_bytes()
}

#[test]
fn the_header_tells_the_length_unit() {
    assert_eq!(read_unit(&drawing("4")), Some("mm"));
    assert_eq!(read_unit(&drawing("1")), Some("in"));
    assert_eq!(read_unit(&drawing("0")), None, "a drawing without a unit");
    assert_eq!(read_unit(b"0\nEOF\n"), None);
}

#[test]
fn each_size_of_a_curve_follows_the_factor() {
    let (curves, _) = read_curves(&drawing("4"));
    let expected = DrawingCurve::Line([0.5, 1.0], [1.5, 2.0]);
    assert_eq!(curves[0].scaled(0.5), expected);
    let circle = DrawingCurve::Circle([2.0, 4.0], 6.0);
    assert_eq!(circle.scaled(0.5), DrawingCurve::Circle([1.0, 2.0], 3.0));
}

#[test]
fn a_drawing_with_parametric_constraints_is_known() {
    assert!(has_constraints(b"0\nACDBASSOCNETWORK\n"));
    assert!(!has_constraints(&drawing("4")));
}
