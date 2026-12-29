// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension tool and the Measure command on straight lines and points in the live window
//! (#4430). A line has the number of its place in the sketch: 0 is the first one.

use super::super::{
    measure_tool,
    pick::{self, Target},
    shared_asserts::active_sketch_entities,
};
use super::{annotation, ops::fetch_active_dimensions, round_tool};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

type Place = [f64; 2];

const SOLVE_TIME: Duration = Duration::from_millis(3000);
/// Sizes in the steps have three decimals, in millimeters.
const ROUNDED_MM: f64 = 0.0006;
/// Parts of a line from its first end to a click on its curve, the usual one first: its middle is a
/// pick of its own.
const INSIDE_PARTS: [f64; 7] = [0.27, 0.73, 0.35, 0.65, 0.18, 0.82, 0.9];
/// Space between a click on a curve and each point or other line, for each centimeter of the line:
/// a click in reach of one of these selects it in place of the curve.
const POINT_SPACE: f64 = 0.06;
/// Space between a line and a place below it, in centimeters for each centimeter of the line.
const BELOW_PART: f64 = 0.25;

/// The two ends of the line `number`, in centimeters.
///
/// # Example
/// `line_tool::ends(world, 0)`
pub(in crate::steps::sketch) fn ends(world: &BddWorld, number: usize) -> [Place; 2] {
    let rows = active_sketch_entities(world);
    let mut lines = rows.iter().filter(|row| row.kind == "line");
    let line = lines.nth(number).map(places);
    let line = line.unwrap_or_else(|| panic!("line {number}: expected it in the sketch"));
    <[Place; 2]>::try_from(line).unwrap_or_else(|found| panic!("ends of a line: got {found:?}"))
}

fn places(row: &oblikovati_api::wire::SketchEntityInfo) -> Vec<Place> {
    let points = row.points.iter().flatten().flatten();
    let pairs = points.filter_map(|point| Place::try_from(point.as_slice()).ok());
    pairs.collect()
}

/// Both ends of the line `number` as places to click.
///
/// # Example
/// `measure_tool::select(world, &line_tool::both_ends(world, 0))`
pub(in crate::steps::sketch) fn both_ends(world: &BddWorld, number: usize) -> [Target; 2] {
    ends(world, number).map(Target::At)
}

/// The curve of the line `number`, away from its middle, from each point and from the other lines.
///
/// # Example
/// `pick::click(world, line_tool::curve(world, 1))`
pub(in crate::steps::sketch) fn curve(world: &BddWorld, number: usize) -> Target {
    let rows = active_sketch_entities(world);
    let of_kind = |kind: &'static str| rows.iter().filter(move |row| row.kind == kind);
    let points = of_kind("point").flat_map(places).chain([[0.0; 2]]);
    let mut obstacles: Vec<[Place; 2]> = points.map(|at| [at, at]).collect();
    let others = (0..of_kind("line").count()).filter(|other| *other != number);
    obstacles.extend(others.map(|other| ends(world, other)));
    Target::At(clear_place(ends(world, number), &obstacles))
}

/// The first place on the line that has space to all `obstacles`, else the one with the most space.
/// A point is an obstacle with two equal ends.
fn clear_place(line: [Place; 2], obstacles: &[[Place; 2]]) -> Place {
    let space = |at: Place| {
        let gaps = obstacles.iter().map(|obstacle| gap_to(at, *obstacle));
        gaps.fold(f64::INFINITY, f64::min)
    };
    let places = INSIDE_PARTS.map(|part| place_along(line, part));
    let wanted = length_of(line) * POINT_SPACE;
    let clear = places.into_iter().find(|at| space(*at) >= wanted);
    let by_space = |a: &Place, b: &Place| space(*a).total_cmp(&space(*b));
    let most = || places.into_iter().max_by(by_space);
    clear.or_else(most).unwrap_or(places[0])
}

/// The distance from `at` to the nearest place of the straight piece `line`.
fn gap_to(at: Place, line: [Place; 2]) -> f64 {
    let [from, to] = line;
    let along = [to[0] - from[0], to[1] - from[1]];
    let square = along[0].powi(2) + along[1].powi(2);
    let reach = (at[0] - from[0]) * along[0] + (at[1] - from[1]) * along[1];
    let part = if square > 0.0 {
        (reach / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    length_of([at, place_along(line, part)])
}

/// The middle of the line `number`.
///
/// # Example
/// `pick::click(world, line_tool::middle(world, 0))`
pub(in crate::steps::sketch) fn middle(world: &BddWorld, number: usize) -> Target {
    along(ends(world, number), 0.5)
}

fn along(line: [Place; 2], part: f64) -> Target {
    Target::At(place_along(line, part))
}

fn place_along([from, to]: [Place; 2], part: f64) -> Place {
    [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// A place straight below the middle of the line `number`.
///
/// # Example
/// `pick::hover(world, line_tool::below(world, 1))`
pub(in crate::steps::sketch) fn below(world: &BddWorld, number: usize) -> Target {
    let [from, to] = ends(world, number);
    let space = length_of([from, to]) * BELOW_PART;
    Target::At([(from[0] + to[0]) / 2.0, from[1].min(to[1]) - space])
}

/// The points that no line uses, without the origin of the sketch.
///
/// # Example
/// `line_tool::free_points(world)`
pub(in crate::steps::sketch) fn free_points(world: &BddWorld) -> Vec<Target> {
    let rows = active_sketch_entities(world);
    let of_kind = |kind: &'static str| rows.iter().filter(move |row| row.kind == kind);
    let used: Vec<Place> = of_kind("line").flat_map(places).collect();
    let free = |at: &Place| !used.contains(at) && *at != [0.0, 0.0];
    let points = of_kind("point").flat_map(places).filter(free);
    points.map(Target::At).collect()
}

/// Start General Dimension and select `picks`, one after the other.
///
/// # Example
/// `line_tool::select(world, &line_tool::both_ends(world, 1))`
pub(in crate::steps::sketch) fn select(world: &mut BddWorld, picks: &[Target]) {
    round_tool::leave(world);
    round_tool::press_d(world);
    for target in picks {
        pick::click(world, *target);
    }
    expect::status(world, &["Click the place of the text"]);
}

/// Select `picks` and choose `measure` in the menu, for example "Horizontal".
///
/// # Example
/// `line_tool::select_size(world, &[line_tool::curve(world, 0)], "Vertical")`
pub(in crate::steps::sketch) fn select_size(world: &mut BddWorld, picks: &[Target], measure: &str) {
    select(world, picks);
    pick::right_click(world, Target::Empty);
    annotation::choose_row(world, measure);
}

/// Select `picks`, choose `measure`, and click the place of the text.
///
/// # Example
/// `line_tool::place_size(world, &[line_tool::curve(world, 1)], "Vertical")`
pub(in crate::steps::sketch) fn place_size(world: &mut BddWorld, picks: &[Target], measure: &str) {
    annotation::note_shape(world);
    select_size(world, picks, measure);
    annotation::place_text(world);
}

/// Place a size that must have the value `first`, then type `value` and leave the tool.
///
/// # Example
/// `line_tool::make(world, (&picks, "Horizontal"), ("15.4147014 mm", "20"))`
pub(in crate::steps::sketch) fn make(
    world: &mut BddWorld,
    (picks, measure): (&[Target], &str),
    (first, value): (&str, &str),
) {
    place_size(world, picks, measure);
    expect::field_value(world, "Value", first);
    annotation::type_value(world, value);
    round_tool::leave(world);
}

/// Accept the open editor as it is, and leave the tool.
///
/// # Example
/// `line_tool::accept(world)`
pub(in crate::steps::sketch) fn accept(world: &mut BddWorld) {
    super::ops::tap_key(world, "Return");
    round_tool::editor_closed(world);
    round_tool::leave(world);
}

/// Type `value` in the open editor and see its text and the movement that it makes.
///
/// # Example
/// `line_tool::moved_to(world, "40")`
pub(in crate::steps::sketch) fn moved_to(world: &BddWorld, text: &str) {
    round_tool::editor_closed(world);
    annotation::shown(world, &[text]);
    annotation::shape_changed(world);
}

/// A size follows the pointer: the view has one number more than the sketch has dimensions.
///
/// # Example
/// `line_tool::size_follows_pointer(world)`
pub(in crate::steps::sketch) fn size_follows_pointer(world: &BddWorld) {
    let placed = fetch_active_dimensions(world).len();
    let extra = || (round_tool::numbers_in_view(world) == placed + 1).then_some(());
    let found = wait_for(SOLVE_TIME, extra);
    let shown = round_tool::numbers_in_view(world);
    assert!(
        found.is_some(),
        "size at the pointer: expected {} numbers in the view, found {shown}",
        placed + 1
    );
}

fn length_of([from, to]: [Place; 2]) -> f64 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}

/// The line `number` has the length `millimetres`.
///
/// # Example
/// `line_tool::is_long(world, 0, 40.162)`
pub(in crate::steps::sketch) fn is_long(world: &BddWorld, number: usize, millimetres: f64) {
    let length = || length_of(ends(world, number)) * 10.0;
    settles(&format!("length of line {number}"), length, millimetres);
}

/// The ends of the line `number` have the distances `millimetres` along the two sketch axes.
///
/// # Example
/// `line_tool::spans(world, 0, [20.0, 50.0])`
pub(in crate::steps::sketch) fn spans(world: &BddWorld, number: usize, millimetres: [f64; 2]) {
    for (axis, expected) in millimetres.into_iter().enumerate() {
        let span = || {
            let [from, to] = ends(world, number);
            (to[axis] - from[axis]).abs() * 10.0
        };
        settles(&format!("line {number} along axis {axis}"), span, expected);
    }
}

fn settles(name: &str, read: impl Fn() -> f64, expected: f64) {
    let fits = || ((read() - expected).abs() < ROUNDED_MM).then_some(());
    let settled = wait_for(SOLVE_TIME, fits);
    let found = read();
    assert!(
        settled.is_some(),
        "{name}: expected {expected} mm, got {found} mm"
    );
}

/// Measure tells these distances along the model axes, for example `[("Y", "20.000")]`.
///
/// # Example
/// `line_tool::deltas(world, &[("X", "0.000"), ("Y", "25.597")])`
pub(in crate::steps::sketch) fn deltas(world: &BddWorld, expected: &[(&str, &str)]) {
    let rows = measure_tool::rows(world);
    let row = rows.iter().find_map(|row| row.strip_prefix("Delta ("));
    let row = row.unwrap_or_else(|| panic!("Measure: expected a Delta row in {rows:?}"));
    let numbers = row.trim_end_matches(") mm").split(", ");
    let shown: Vec<_> = ["X", "Y", "Z"].into_iter().zip(numbers).collect();
    for wanted in expected {
        assert!(shown.contains(wanted), "Delta {wanted:?}: got {shown:?}");
    }
}

/// Measure has two points as its items.
///
/// # Example
/// `line_tool::two_points_measured(world)`
pub(in crate::steps::sketch) fn two_points_measured(world: &BddWorld) {
    measure_tool::reports(world, &["Selection 1: Point", "Selection 2: Point"]);
}

#[cfg(test)]
mod tests {
    use super::clear_place;

    const LINE: [[f64; 2]; 2] = [[0.0, 0.0], [10.0, 0.0]];

    #[test]
    fn the_usual_place_stays_when_no_point_is_near() {
        assert_eq!(clear_place(LINE, &LINE.map(|at| [at; 2])), [2.7, 0.0]);
    }

    #[test]
    fn a_point_near_the_usual_place_moves_the_click() {
        assert_eq!(clear_place(LINE, &[[[2.738, 0.0]; 2]]), [7.3, 0.0]);
    }

    #[test]
    fn a_line_on_top_moves_the_click_to_the_free_part() {
        let on_top = [[-5.0, 0.0], [5.0, 0.0]];
        assert_eq!(clear_place(LINE, &[on_top]), [7.3, 0.0]);
    }

    #[test]
    fn without_a_clear_place_the_widest_space_is_used() {
        let points = [1.8, 2.7, 3.5, 6.5, 7.3, 8.2, 8.6].map(|x| [[x, 0.0]; 2]);
        assert_eq!(clear_place(LINE, &points), [9.0, 0.0]);
    }
}
