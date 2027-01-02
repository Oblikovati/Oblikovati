// SPDX-License-Identifier: GPL-2.0-only
//! The equations of the copy of an equation curve (#4430, #4405).

use super::CopyPlace;
use crate::spatial_sketch::{
    SpatialEquationCoordinateSystem as System, SpatialSketchEquationCurve,
    equation_curve::LENGTH_SCALE,
};

/// The same curve at the place of the copy, with the end points of the source. The new
/// equations are exact and Cartesian, because an oblique mirror and a
/// movement across the axis have no cylindrical form.
pub(super) fn copied(
    source: &SpatialSketchEquationCurve,
    place: CopyPlace,
) -> SpatialSketchEquationCurve {
    let coordinates = cartesian(source);
    let equation = |row: usize| copied_coordinate(&coordinates, place, row);
    let [expr_1, expr_2, expr_3] = [0, 1, 2].map(equation);
    SpatialSketchEquationCurve {
        coordinate_system: System::Cartesian,
        expr_1,
        expr_2,
        expr_3,
        ..source.clone()
    }
}

/// The equations of x, y, and z of `source`.
fn cartesian(source: &SpatialSketchEquationCurve) -> [String; 3] {
    let [a, b, c] = [&source.expr_1, &source.expr_2, &source.expr_3];
    match source.coordinate_system {
        System::Cartesian => [a.clone(), b.clone(), c.clone()],
        System::Cylindrical => [
            format!("({a})*cos({b})"),
            format!("({a})*sin({b})"),
            c.clone(),
        ],
        System::Spherical => [
            format!("({a})*sin({b})*cos({c})"),
            format!("({a})*sin({b})*sin({c})"),
            format!("({a})*cos({b})"),
        ],
    }
}

/// One row of the placement matrix as an equation. An exact zero gives no term, thus a mirror
/// across an origin plane keeps short equations.
fn copied_coordinate(coordinates: &[String; 3], place: CopyPlace, row: usize) -> String {
    let mut terms = Vec::new();
    for (column, coordinate) in coordinates.iter().enumerate() {
        let axis = std::array::from_fn(|at| if at == column { 1.0 } else { 0.0 });
        let factor = place.direction(axis)[row];
        if factor == 1.0 {
            terms.push(format!("({coordinate})"));
        } else if factor != 0.0 {
            terms.push(format!("({factor})*({coordinate})"));
        }
    }
    let shift = place.point([0.0; 3])[row] / LENGTH_SCALE;
    if shift != 0.0 {
        terms.push(format!("({shift})"));
    }
    terms.join("+")
}
