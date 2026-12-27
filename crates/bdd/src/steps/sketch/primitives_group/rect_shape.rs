// SPDX-License-Identifier: GPL-2.0-only
//! The shape of a rectangle in the active sketch: its sides, its diagonals, and what an edit
//! moved (#4430).

use super::{
    super::{dimensions_group::annotation, pick, shared_asserts::active_sketch_entities},
    rect_tool::{EMPTY_VIEW, FIRST, OBLIQUE, no_warning},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

type Place = [f64; 2];
pub(in crate::steps::sketch) type Ends = [Place; 2];

pub(in crate::steps::sketch) const CHANGE_TIME: Duration = Duration::from_millis(3000);
/// Sizes in the steps have three decimals, in millimeters.
pub(in crate::steps::sketch) const ROUNDED_MM: f64 = 0.0006;
/// The place in the scenario state for the number of lines before the command.
const LINES_BEFORE: &str = "lines_before";
/// The place in the scenario state for the lines before an edit.
const RECTANGLE_BEFORE: &str = "rectangle_before";

pub(in crate::steps::sketch) fn lines(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let rows = active_sketch_entities(world).into_iter();
    rows.filter(|row| row.kind == "line").collect()
}

pub(in crate::steps::sketch) fn note_lines(world: &mut BddWorld) {
    let count = lines(world).len().to_string();
    world.sketch.kv.insert(LINES_BEFORE.into(), count);
}

pub(super) fn lines_before(world: &BddWorld) -> usize {
    let noted = world.sketch.kv.get(LINES_BEFORE);
    noted.and_then(|count| count.parse().ok()).unwrap_or(0)
}

/// The lines of the newest rectangle: four sides, and then its construction diagonals.
fn new_lines(world: &BddWorld) -> Vec<SketchEntityInfo> {
    lines(world).split_off(lines_before(world))
}

pub(in crate::steps::sketch) fn ends_of(line: &SketchEntityInfo) -> Ends {
    let points = line.points.iter().flatten().flatten();
    let pairs: Vec<Place> = points
        .filter_map(|point| Place::try_from(point.as_slice()).ok())
        .collect();
    <Ends>::try_from(pairs).unwrap_or_else(|found| panic!("ends of a line: got {found:?}"))
}

/// Exactly one new rectangle is in the sketch: four connected sides with right corners.
///
/// # Example
/// `rect_shape::is_drawn(world)`
pub(in crate::steps::sketch) fn is_drawn(world: &BddWorld) {
    let is_there = wait_for(CHANGE_TIME, || (sides(world).len() == 4).then_some(()));
    let sides = sides(world);
    assert!(
        is_there.is_some(),
        "new rectangle: expected 4 sides, got {}",
        sides.len()
    );
    for number in 0..4 {
        let (here, next) = (sides[number], sides[(number + 1) % 4]);
        let shared = here
            .iter()
            .any(|end| next.iter().any(|other| gap_mm(*end, *other) < ROUNDED_MM));
        assert!(
            shared,
            "sides {number} and the next one: expected a shared end, got {sides:?}"
        );
        let turn = dot(direction(here), direction(next));
        assert!(
            turn.abs() < 1.0e-6,
            "corner {number}: expected a right angle, got {sides:?}"
        ); // tol:test
    }
}

fn sides(world: &BddWorld) -> Vec<Ends> {
    let new = new_lines(world);
    let solid = new.iter().filter(|line| !line.construction);
    solid.map(ends_of).collect()
}

fn diagonals(world: &BddWorld) -> Vec<Ends> {
    let new = new_lines(world);
    let construction = new.iter().filter(|line| line.construction);
    construction.map(ends_of).collect()
}

pub(super) fn gap_mm(a: Place, b: Place) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0
}

pub(in crate::steps::sketch) fn direction([a, b]: Ends) -> Place {
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
}

fn dot(a: Place, b: Place) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// The new rectangle has two construction diagonals that cross in its middle.
///
/// # Example
/// `rect_shape::has_diagonals(world)`
pub(in crate::steps::sketch) fn has_diagonals(world: &BddWorld) {
    is_drawn(world);
    let found = diagonals(world);
    assert_eq!(
        found.len(),
        2,
        "construction diagonals of the rectangle: got {found:?}"
    );
    let [first, second] = [middle(found[0]), middle(found[1])];
    assert!(
        gap_mm(first, second) < ROUNDED_MM,
        "diagonals {found:?}: expected one middle"
    );
}

fn middle([a, b]: Ends) -> Place {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// The middle of the new rectangle is at the first pick; a pixel of the view is the tolerance.
///
/// # Example
/// `rect_shape::is_centered_on_first(world)`
pub(in crate::steps::sketch) fn is_centered_on_first(world: &BddWorld) {
    has_diagonals(world);
    let center = middle(diagonals(world)[0]);
    let pixel_mm = 2.0 * EMPTY_VIEW * 10.0 / 380.0;
    assert!(
        gap_mm(center, FIRST) < pixel_mm,
        "center: expected {FIRST:?}, got {center:?}"
    );
}

/// The first side has the direction from the first pick to the second one.
///
/// # Example
/// `rect_shape::has_picked_direction(world)`
pub(in crate::steps::sketch) fn has_picked_direction(world: &BddWorld) {
    is_drawn(world);
    let turn = dot(direction(sides(world)[0]), direction([FIRST, OBLIQUE]));
    assert!(
        turn > 0.999,
        "first side: expected the direction of the picks, got cosine {turn}"
    );
}

/// The first side is not along an axis of the sketch.
///
/// # Example
/// `rect_shape::is_oblique(world)`
pub(in crate::steps::sketch) fn is_oblique(world: &BddWorld) {
    is_drawn(world);
    let [x, y] = direction(sides(world)[0]);
    assert!(
        x.abs() > 0.1 && y.abs() > 0.1,
        "first side: expected oblique, got [{x}, {y}]"
    );
}

/// All sides are along the axes of the sketch.
///
/// # Example
/// `rect_shape::is_axis_aligned(world)`
pub(in crate::steps::sketch) fn is_axis_aligned(world: &BddWorld) {
    is_drawn(world);
    for side in sides(world) {
        let [x, y] = direction(side);
        assert!(
            (x * y).abs() < 1.0e-6,
            "side {side:?}: expected along an axis"
        ); // tol:test
    }
}

/// The sketch has the lines that it had before the command, and no more.
///
/// # Example
/// `rect_shape::nothing_new(world)`
pub(in crate::steps::sketch) fn nothing_new(world: &BddWorld) {
    let is_same = || (lines(world).len() == lines_before(world)).then_some(());
    let found = wait_for(CHANGE_TIME, is_same);
    let (before, now) = (lines_before(world), lines(world).len());
    assert!(
        found.is_some(),
        "lines of the sketch: expected {before}, got {now}"
    );
}

/// No warning is open, and the command drew nothing.
///
/// # Example
/// `rect_shape::no_warning_and_nothing_new(world)`
pub(in crate::steps::sketch) fn no_warning_and_nothing_new(world: &BddWorld) {
    no_warning(world);
    nothing_new(world);
}

/// Ready is in the status bar, and the command left nothing in the sketch.
///
/// # Example
/// `rect_shape::ready_and_nothing_new(world)`
pub(in crate::steps::sketch) fn ready_and_nothing_new(world: &BddWorld) {
    expect::status(world, &["Ready"]);
    nothing_new(world);
}

/// The four sides of the first rectangle. The side 0 has the length.
pub(in crate::steps::sketch) fn rectangle_sides(world: &BddWorld) -> Vec<Ends> {
    let rows = lines(world);
    let solid = rows.iter().filter(|line| !line.construction);
    let sides: Vec<Ends> = solid.map(ends_of).take(4).collect();
    assert_eq!(sides.len(), 4, "sides of the rectangle: got {sides:?}");
    sides
}

pub(in crate::steps::sketch) fn length_mm([a, b]: Ends) -> f64 {
    gap_mm(a, b)
}

fn has_lengths(found: &[Ends], wanted: [f64; 2]) -> bool {
    let fits = |length: f64| {
        let same = |side: &&Ends| (length_mm(**side) - length).abs() < ROUNDED_MM;
        found.iter().filter(same).count() >= 2
    };
    found.len() == 4 && wanted.into_iter().all(fits)
}

fn settle_lengths(read: impl Fn() -> Vec<Ends>, wanted: [f64; 2]) {
    let fits = wait_for(CHANGE_TIME, || has_lengths(&read(), wanted).then_some(()));
    let found: Vec<f64> = read().into_iter().map(length_mm).collect();
    assert!(
        fits.is_some(),
        "sides: expected {wanted:?} mm, got {found:?}"
    );
}

/// Two sides of the first rectangle have the first length and two have the second, in millimeters.
///
/// # Example
/// `rect_shape::sides_are_somewhere(world, [6.0, 4.0])`
pub(in crate::steps::sketch) fn sides_are_somewhere(world: &BddWorld, lengths: [f64; 2]) {
    settle_lengths(|| rectangle_sides(world), lengths);
}

/// The first two sides have these lengths, in millimeters.
///
/// # Example
/// `rect_shape::sides_are(world, [6.0, 4.0])`
pub(in crate::steps::sketch) fn sides_are(world: &BddWorld, lengths: [f64; 2]) {
    sides_are_somewhere(world, lengths);
    let first = length_mm(rectangle_sides(world)[0]);
    assert!(
        (first - lengths[0]).abs() < ROUNDED_MM,
        "first side: got {first} mm"
    );
}

/// The new rectangle has the size `along` along the sketch axes X and Y, in millimeters.
///
/// # Example
/// `rect_shape::new_sides_are(world, [10.0, 6.0])`
pub(in crate::steps::sketch) fn new_sides_are(world: &BddWorld, along: [f64; 2]) {
    settle_lengths(|| sides(world), along);
    assert_box(&sides(world), along);
}

/// The first rectangle has the size `along` along the sketch axes X and Y, in millimeters. In the
/// Right view these are the height and the width.
///
/// # Example
/// `rect_shape::sides_along_axes(world, [8.0, 4.0])`
pub(in crate::steps::sketch) fn sides_along_axes(world: &BddWorld, along: [f64; 2]) {
    sides_are_somewhere(world, along);
    assert_box(&rectangle_sides(world), along);
}

fn assert_box(sides: &[Ends], along: [f64; 2]) {
    let [low, high] = bounds(sides);
    for axis in [0, 1] {
        let size = (high[axis] - low[axis]) * 10.0;
        let same = (size - along[axis]).abs() < ROUNDED_MM;
        assert!(
            same,
            "size along axis {axis}: expected {} mm, got {size} mm",
            along[axis]
        );
    }
}

fn bounds(sides: &[Ends]) -> Ends {
    let start = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    sides.iter().flatten().fold(start, |[low, high], at| {
        [
            [low[0].min(at[0]), low[1].min(at[1])],
            [high[0].max(at[0]), high[1].max(at[1])],
        ]
    })
}

/// The new rectangle goes from `corner` to the right by `size[0]` and up by `size[1]` in the view,
/// in millimeters.
///
/// # Example
/// `rect_shape::extends_from(world, [-4.0, -6.0], [4.0, 6.0])`
pub(in crate::steps::sketch) fn extends_from(world: &BddWorld, corner: Place, size: [f64; 2]) {
    let far = [corner[0] + size[0], corner[1] + size[1]];
    let pixel_mm = 0.2;
    let corners: Vec<Place> = sides(world).into_iter().flatten().collect();
    for wanted in [corner, far].map(|place| pick::from_view(world, place)) {
        let near = corners.iter().any(|at| gap_mm(*at, wanted) < pixel_mm);
        assert!(near, "corner at {wanted:?}: expected one of {corners:?}");
    }
}

/// The new rectangle covers a part of the ellipse of the fixture: it has the center or a named
/// point of the ellipse inside.
///
/// # Example
/// `rect_shape::overlaps_ellipse(world)`
pub(in crate::steps::sketch) fn overlaps_ellipse(world: &BddWorld) {
    let [low, high] = bounds(&sides(world));
    let rows = active_sketch_entities(world);
    let ellipse = rows.iter().find(|row| row.kind.contains("llip"));
    let ellipse = ellipse.expect("an ellipse in the fixture");
    let points = ellipse.points.iter().flatten().flatten();
    let mut points = points.filter_map(|point| Place::try_from(point.as_slice()).ok());
    let inside = |at: Place| (0..2).all(|axis| (low[axis]..=high[axis]).contains(&at[axis]));
    assert!(
        points.any(inside),
        "rectangle {low:?} to {high:?}: expected {ellipse:?} inside"
    );
}

/// The first rectangle is complete.
///
/// # Example
/// `rect_shape::has_four_sides(world)`
pub(in crate::steps::sketch) fn has_four_sides(world: &BddWorld) {
    let sides = rectangle_sides(world);
    let turn = dot(direction(sides[0]), direction(sides[1]));
    assert!(
        turn.abs() < 1.0e-6,
        "sides {sides:?}: expected a right angle"
    ); // tol:test
}

/// The sketch has two construction diagonals with one middle.
///
/// # Example
/// `rect_shape::has_diagonals_in_fixture(world)`
pub(in crate::steps::sketch) fn has_diagonals_in_fixture(world: &BddWorld) {
    let found = all_diagonals(world);
    assert_eq!(found.len(), 2, "construction diagonals: got {found:?}");
    let apart = gap_mm(middle(found[0]), middle(found[1]));
    assert!(
        apart < ROUNDED_MM,
        "diagonals {found:?}: expected one middle"
    );
}

fn all_diagonals(world: &BddWorld) -> Vec<Ends> {
    let rows = lines(world);
    let construction = rows.iter().filter(|line| line.construction);
    construction.map(ends_of).collect()
}

/// The middle of the first construction diagonal.
pub(in crate::steps::sketch) fn center(world: &BddWorld) -> Place {
    let diagonals = all_diagonals(world);
    middle(*diagonals.first().expect("a construction diagonal"))
}

/// The construction diagonal with an end at `first`, with that end first.
pub(in crate::steps::sketch) fn diagonal_from(world: &BddWorld, first: Place) -> Ends {
    let found = all_diagonals(world);
    let turned = found.iter().flat_map(|[a, b]| [[*a, *b], [*b, *a]]);
    let nearest = turned.min_by(|a, b| gap_mm(a[0], first).total_cmp(&gap_mm(b[0], first)));
    nearest.expect("a construction diagonal")
}

/// Keep the sides and the center, to compare them after an edit.
///
/// # Example
/// `rect_shape::note_shape(world); rect_shape::middle_moved(world)`
pub(in crate::steps::sketch) fn note_shape(world: &mut BddWorld) {
    annotation::note_shape(world);
    let ends: Vec<Ends> = lines(world).iter().map(ends_of).collect();
    let ends = serde_json::to_string(&ends).expect("lines as JSON");
    world.sketch.kv.insert(RECTANGLE_BEFORE.into(), ends);
}

pub(in crate::steps::sketch) fn noted(world: &BddWorld) -> Vec<Ends> {
    let ends = world.sketch.kv.get(RECTANGLE_BEFORE);
    let ends = ends.expect("the rectangle before the edit: expected a step that keeps it");
    serde_json::from_str(ends).expect("lines as JSON")
}

/// Wait until `moved_mm` fits, and fail with the last number.
pub(in crate::steps::sketch) fn moves(
    name: &str,
    moved_mm: impl Fn() -> f64,
    fits: impl Fn(f64) -> bool,
) {
    let settled = wait_for(CHANGE_TIME, || fits(moved_mm()).then_some(()));
    let moved = moved_mm();
    assert!(settled.is_some(), "{name}: moved by {moved} mm");
}

fn noted_middle(world: &BddWorld) -> Place {
    let before = noted(world);
    let rows = lines(world);
    let diagonal = rows.iter().position(|line| line.construction);
    middle(before[diagonal.expect("a construction diagonal")])
}

/// The diagonals cross at a different place than before the edit.
///
/// # Example
/// `rect_shape::middle_moved(world)`
pub(in crate::steps::sketch) fn middle_moved(world: &BddWorld) {
    let before = noted_middle(world);
    moves(
        "crossing",
        || gap_mm(before, center(world)),
        |moved| moved > 0.1,
    );
}

/// The crossing of the diagonals went along the sketch X axis, which is the model Y axis.
///
/// # Example
/// `rect_shape::middle_rose_by(world, 1.0)`
pub(in crate::steps::sketch) fn middle_rose_by(world: &BddWorld, millimeters: f64) {
    let before = noted_middle(world)[0];
    let rise = || (center(world)[0] - before) * 10.0;
    moves("crossing", rise, |rise| {
        (rise - millimeters).abs() < ROUNDED_MM
    });
}

/// The top edge and the crossing of the diagonals are higher in the Right view.
///
/// # Example
/// `rect_shape::top_and_middle_rose(world)`
pub(in crate::steps::sketch) fn top_and_middle_rose(world: &BddWorld) {
    let before = noted_middle(world)[0];
    moves(
        "crossing",
        || (center(world)[0] - before) * 10.0,
        |rise| rise > 0.1,
    );
    let top = bounds(&noted(world))[1][0];
    let now = || bounds(&rectangle_sides(world))[1][0];
    moves("top edge", || (now() - top) * 10.0, |rise| rise > 0.1);
}

/// The bottom edge is at its place from before the edit.
///
/// # Example
/// `rect_shape::bottom_stayed(world)`
pub(in crate::steps::sketch) fn bottom_stayed(world: &BddWorld) {
    let bottom = bounds(&noted(world))[0][0];
    let now = || bounds(&rectangle_sides(world))[0][0];
    moves(
        "bottom edge",
        || (now() - bottom).abs() * 10.0,
        |gap| gap < ROUNDED_MM,
    );
}

/// One side parallel to the side `side` is at its place from before the edit.
///
/// # Example
/// `rect_shape::side_stayed(world, 0)`
pub(in crate::steps::sketch) fn side_stayed(world: &BddWorld, side: usize) {
    let before = noted(world);
    let shift = |number: usize| {
        let now = rectangle_sides(world)[number];
        gap_mm(before[number][0], now[0]).max(gap_mm(before[number][1], now[1]))
    };
    let least = || shift(side).min(shift(side + 2));
    moves("side", least, |gap| gap < ROUNDED_MM);
}
