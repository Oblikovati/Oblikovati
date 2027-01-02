// SPDX-License-Identifier: GPL-2.0-only
//! The places and the color of the length dimension of a line of the 3D sketch (#4430).

use crate::a11y::A11yNode;
use crate::steps::sketch::{menu_covers, pixel_has_selection_color};
use crate::steps::sketch3d::{marks, shared_live::CHANGE_TIME};
use crate::wait::wait_for;
use crate::world::BddWorld;

type Pixel = [i16; 2];

/// The text of the length dimension that the scenarios add.
const LENGTH: &str = "30";
/// The free space between the bounds of the text and the dimension line.
const TEXT_GAP: i16 = 5;
/// Places along the dimension line, away from the text.
const LINE_PARTS: [f64; 4] = [0.2, 0.3, 0.7, 0.8];
/// Places along an extension line.
const SIDE_PARTS: [f64; 4] = [0.25, 0.4, 0.6, 0.8];
/// The place of a click on the dimension line, from its start.
const BESIDE_TEXT: f64 = 0.85;

/// The left, the top, the width, and the height of the text.
fn text_bounds(world: &BddWorld) -> [i16; 4] {
    let is_text = |node: &A11yNode| node.role != "button" && node.name == LENGTH;
    let find = || {
        let nodes = world.query_widgets().ok()?;
        nodes.iter().find(|node| is_text(node))?.bounds
    };
    wait_for(CHANGE_TIME, find).unwrap_or_else(|| panic!("dimension {LENGTH:?}: expected its text"))
}

fn middle([x, y, width, height]: [i16; 4]) -> Pixel {
    [x + width / 2, y + height / 2]
}

/// The middle of the text.
///
/// # Example
/// `length_dimension::text(world)`
pub(super) fn text(world: &BddWorld) -> Pixel {
    middle(text_bounds(world))
}

/// A place on the dimension line of `measured`, away from the text.
///
/// # Example
/// `length_dimension::on_line(world, [[100, 50], [200, 50]])`
pub(super) fn on_line(world: &BddWorld, measured: [Pixel; 2]) -> Pixel {
    part_of(dimension_line(text_bounds(world), measured), BESIDE_TEXT)
}

/// The middle of the extension line at the start of `measured`.
///
/// # Example
/// `length_dimension::on_extension(world, [[100, 50], [200, 50]])`
pub(super) fn on_extension(world: &BddWorld, measured: [Pixel; 2]) -> Pixel {
    let line = dimension_line(text_bounds(world), measured);
    part_of([measured[0], line[0]], 0.5)
}

/// Each visible part of the dimension line and of the extension lines of `measured` has the color
/// of the selection, or none has it. A menu can cover some parts, but not all of them.
///
/// # Example
/// `length_dimension::has_selection_color(world, [[100, 50], [200, 50]], true)`
pub(super) fn has_selection_color(world: &mut BddWorld, measured: [Pixel; 2], chosen: bool) {
    let line = dimension_line(text_bounds(world), measured);
    let sides = [0, 1].map(|end| [measured[end], line[end]]);
    let of_sides = sides
        .into_iter()
        .flat_map(|side| SIDE_PARTS.map(|part| part_of(side, part)));
    let places = LINE_PARTS.map(|part| part_of(line, part));
    let places = places.into_iter().chain(of_sides);
    let places: Vec<Pixel> = places
        .filter(|at| !menu_covers(world, *at) && !mark_covers(world, *at))
        .collect();
    assert!(
        !places.is_empty(),
        "dimension {LENGTH:?}: a menu covers all of it"
    );
    for at in places {
        pixel_has_selection_color(world, at, chosen);
    }
}

/// The mark of a relation can stand on the start of an extension line.
fn mark_covers(world: &BddWorld, [x, y]: Pixel) -> bool {
    let bounds = marks::glyphs(world)
        .into_iter()
        .filter_map(|mark| mark.bounds);
    let holds = |[left, top, width, height]: [i16; 4]| {
        (left..=left + width).contains(&x) && (top..=top + height).contains(&y)
    };
    bounds.into_iter().any(holds)
}

/// The dimension line is parallel to the measured line. Its text is above it, or at the right of a
/// steep line.
fn dimension_line(text: [i16; 4], [start, end]: [Pixel; 2]) -> [Pixel; 2] {
    let [across, up] = [0, 1].map(|axis| (end[axis] - start[axis]).abs());
    let [x, y] = middle(text);
    let middle = if up > across {
        [x - text[2] / 2 - TEXT_GAP, y]
    } else {
        [x, y + text[3] / 2 + TEXT_GAP]
    };
    let half = [0, 1].map(|axis| (end[axis] - start[axis]) / 2);
    [
        [middle[0] - half[0], middle[1] - half[1]],
        [middle[0] + half[0], middle[1] + half[1]],
    ]
}

fn part_of([from, to]: [Pixel; 2], part: f64) -> Pixel {
    [0, 1].map(|axis| from[axis] + (f64::from(to[axis] - from[axis]) * part).round() as i16)
}

#[cfg(test)]
mod tests {
    use super::{dimension_line, part_of};

    #[test]
    fn the_dimension_line_is_below_its_text() {
        let line = dimension_line([140, 80, 20, 14], [[100, 50], [200, 50]]);
        assert_eq!(line, [[100, 99], [200, 99]]);
        assert_eq!(part_of(line, 0.25), [125, 99]);
    }

    #[test]
    fn a_steep_dimension_line_is_at_the_left_of_its_text() {
        let line = dimension_line([140, 80, 20, 14], [[100, 0], [100, 100]]);
        assert_eq!(line, [[135, 37], [135, 137]]);
    }
}
