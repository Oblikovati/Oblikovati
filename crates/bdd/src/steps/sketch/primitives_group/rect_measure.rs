// SPDX-License-Identifier: GPL-2.0-only
//! Measure on the sides, the corners, and the diagonals of a rectangle in the active sketch (#4430).

use super::{
    super::{
        dimensions_group::line_tool::curve,
        measure_tool,
        pick::{self, Target},
    },
    rect_shape::{
        Ends, ROUNDED_MM, center, diagonal_from, direction, ends_of, length_mm, lines,
        rectangle_sides,
    },
    rect_tool::leave,
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;

type Place = [f64; 2];

/// Measure has two curves with these lengths.
///
/// # Example
/// `rect_measure::lengths_measured(world, ["6.000", "4.000"])`
pub(in crate::steps::sketch) fn lengths_measured(world: &BddWorld, lengths: [&str; 2]) {
    measure_tool::reports(world, &["Selection 1: Curve", "Selection 2: Curve"]);
    let lengths = lengths.map(|length| format!("Length {length} mm"));
    measure_tool::reports(world, &[&lengths[0], &lengths[1]]);
}

/// Measure has these rows for two adjacent sides.
///
/// # Example
/// `rect_measure::right_and_touching(world)`
pub(in crate::steps::sketch) fn right_and_touching(world: &BddWorld) {
    measure_tool::reports(world, &["Angle 90.00 deg", "Minimum Distance 0.000 mm"]);
}

/// The side of the first rectangle that runs along the sketch axis `axis`.
pub(in crate::steps::sketch) fn side_along(world: &BddWorld, axis: usize) -> Target {
    let rows = lines(world);
    let along = |line: &SketchEntityInfo| {
        !line.construction && direction(ends_of(line))[axis].abs() > 0.999
    };
    let found = rows.iter().position(along);
    let found = found.unwrap_or_else(|| panic!("a line along sketch axis {axis}: expected one"));
    curve(world, found)
}

/// Measure a side of the first rectangle that runs along sketch axis `axis`.
///
/// # Example
/// `rect_measure::measure_axis(world, 1)`
pub(in crate::steps::sketch) fn measure_axis(world: &mut BddWorld, axis: usize) {
    pick::look_at_sketch(world);
    let side = side_along(world, axis);
    measure_tool::select(world, &[side]);
}

/// Measure a vertical side of the Right view.
///
/// # Example
/// `rect_measure::measure_vertical(world)`
pub(in crate::steps::sketch) fn measure_vertical(world: &mut BddWorld) {
    measure_axis(world, 0);
}

/// Measure a horizontal side of the Right view.
///
/// # Example
/// `rect_measure::measure_horizontal(world)`
pub(in crate::steps::sketch) fn measure_horizontal(world: &mut BddWorld) {
    let side = side_along(world, 1);
    measure_tool::select(world, &[side]);
}

/// Click a place without geometry, and Measure forgets its items.
///
/// # Example
/// `rect_measure::clear_with_canvas(world)`
pub(in crate::steps::sketch) fn clear_with_canvas(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
    expect::text_absent(world, &["Selection 1: "]);
}

/// Measure is not on the screen after the button Done.
///
/// # Example
/// `rect_measure::measure_closed(world)`
pub(in crate::steps::sketch) fn measure_closed(world: &BddWorld) {
    expect::text_absent(world, &["Clear Selections"]);
}

/// Measure two sides of the rectangle: the side 0 has the length, and the side 1 has the width.
///
/// # Example
/// `rect_measure::measure_sides(world, [0, 1])`
pub(in crate::steps::sketch) fn measure_sides(world: &mut BddWorld, sides: [usize; 2]) {
    leave(world);
    pick::look_at_sketch(world);
    let sides = sides.map(|side| rectangle_side(world, side));
    measure_tool::select(world, &sides);
}

fn rectangle_side(world: &BddWorld, side: usize) -> Target {
    let ends = rectangle_sides(world)[side];
    Target::At([0, 1].map(|axis| ends[0][axis] + (ends[1][axis] - ends[0][axis]) * 0.3))
}

/// Measure two adjacent sides that have these lengths, in millimeters.
///
/// # Example
/// `rect_measure::measure_sides_with_lengths(world, [5.0, 6.0])`
pub(in crate::steps::sketch) fn measure_sides_with_lengths(
    world: &mut BddWorld,
    lengths: [f64; 2],
) {
    let all = rectangle_sides(world);
    let places = type_places(&all, lengths);
    measure_sides(world, places);
}

/// Measure the two sides that meet at the corner with the largest sketch coordinates, first the
/// long one.
///
/// # Example
/// `rect_measure::measure_top_corner(world)`
pub(in crate::steps::sketch) fn measure_top_corner(world: &mut BddWorld) {
    let all = rectangle_sides(world);
    let reach = |side: &Ends| side.iter().map(|at| at[0] + at[1]).fold(f64::MIN, f64::max);
    let mut order = [0, 1, 2, 3];
    order.sort_by(|a, b| reach(&all[*b]).total_cmp(&reach(&all[*a])));
    let mut pair = [order[0], order[1]];
    pair.sort_by(|a, b| length_mm(all[*b]).total_cmp(&length_mm(all[*a])));
    measure_sides(world, pair);
}

/// Measure the middle of the construction diagonal.
///
/// # Example
/// `rect_measure::measure_center(world)`
pub(in crate::steps::sketch) fn measure_center(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let center = center(world);
    measure_tool::select(world, &[Target::At(center)]);
}

/// Click the corner of the rectangle that is farthest in the direction `way` of the view: to the
/// right, and up.
///
/// # Example
/// `rect_measure::click_view_corner(world, [-1.0, 1.0])` is the upper left corner.
pub(in crate::steps::sketch) fn click_view_corner(world: &mut BddWorld, way: Place) {
    let [x, y] = pick::from_view(world, way);
    let reach = |corner: &Place| corner[0] * x + corner[1] * y;
    let corners = rectangle_sides(world).into_iter().flatten();
    let corner = corners.max_by(|a, b| reach(a).total_cmp(&reach(b)));
    pick::click(
        world,
        Target::At(corner.expect("a corner of the rectangle")),
    );
}

/// Measure both ends of a construction diagonal, first the end at the model place `first`.
///
/// # Example
/// `rect_measure::measure_diagonal_ends(world, [0.0, -16.863, 33.619])`
pub(in crate::steps::sketch) fn measure_diagonal_ends(world: &mut BddWorld, first: [f64; 3]) {
    // The sketch axes of the fixture are the model axes Y and Z.
    let first = [first[1] / 10.0, first[2] / 10.0];
    let [near, far] = diagonal_from(world, first);
    measure_tool::select(world, &[Target::At(near), Target::At(far)]);
}

/// The numbers of two adjacent sides with these lengths, in millimeters.
fn type_places(sides: &[Ends], lengths: [f64; 2]) -> [usize; 2] {
    lengths.map(|length| {
        let fits = |side: &Ends| (length_mm(*side) - length).abs() < ROUNDED_MM;
        let found = sides.iter().position(fits);
        found.unwrap_or_else(|| panic!("a side of {length} mm: expected one of {sides:?}"))
    })
}

/// Measure shows these distances along the model axes, without their signs, in millimeters.
///
/// # Example
/// `rect_shape::component_differences(world, [0.0, 6.0, 4.0])`
pub(in crate::steps::sketch) fn component_differences(world: &BddWorld, wanted: [f64; 3]) {
    let shown = numbers_of(world, "Delta (").pop().expect("a Delta row");
    for (axis, wanted) in wanted.into_iter().enumerate() {
        let same = (shown[axis].abs() - wanted).abs() < ROUNDED_MM;
        assert!(same, "Delta {axis}: expected {wanted}, got {shown:?}");
    }
}

/// The middle of the two measured points is `wanted`, in millimeters of the model.
///
/// # Example
/// `rect_shape::picked_middle_is(world, [0.0, -17.513, 4.675])`
pub(in crate::steps::sketch) fn picked_middle_is(world: &BddWorld, wanted: [f64; 3]) {
    let picked = numbers_of(world, "Point (");
    let [first, second] = picked.as_slice() else {
        panic!("Measure: expected two points, got {picked:?}");
    };
    for axis in 0..3 {
        let middle = (first[axis] + second[axis]) / 2.0;
        // Both ends are rounded, thus their middle can differ by one last digit.
        let same = (middle - wanted[axis]).abs() < 2.0 * ROUNDED_MM;
        assert!(
            same,
            "middle on axis {axis}: expected {}, got {middle}",
            wanted[axis]
        );
    }
}

/// The numbers of each Measure row that starts with `title`.
fn numbers_of(world: &BddWorld, title: &str) -> Vec<Vec<f64>> {
    let rows = measure_tool::rows(world);
    let found = rows.iter().filter_map(|row| row.strip_prefix(title));
    let numbers = |row: &str| {
        let numbers = row.trim_end_matches(") mm").split(", ");
        numbers
            .map(|number| number.parse().expect("a number"))
            .collect()
    };
    found.map(numbers).collect()
}
