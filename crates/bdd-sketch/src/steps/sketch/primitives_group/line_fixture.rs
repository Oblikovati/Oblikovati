// SPDX-License-Identifier: GPL-2.0-only
//! The lines and the arc of the fixtures of Line, and their rows in Measure (#4430).

use super::super::{
    dimensions_group::line_tool,
    measure_tool,
    pick::{self, Target},
    shared::active_sketch_index,
};
use super::{
    line_draw::{self, SHARED_MM, newest},
    rect_shape::{Ends, ROUNDED_MM, ends_of, gap_mm, length_mm, lines, noted},
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::SketchArgs;

type Place = [f64; 2];

/// The scenario state has the number of relations before the command under this name.
const RELATIONS: &str = "relations_before";

/// The sketch has a line with each of these lengths, in millimeters.
///
/// # Example
/// `line_fixture::has_lengths(world, &[10.0, 13.544])`
pub(in crate::steps::sketch) fn has_lengths(world: &BddWorld, wanted: &[f64]) {
    let found: Vec<f64> = all_ends(world).into_iter().map(length_mm).collect();
    let is_there = |length: &f64| found.iter().any(|it| (it - length).abs() < ROUNDED_MM);
    assert!(
        wanted.iter().all(is_there),
        "lines: expected the lengths {wanted:?} mm, got {found:?}"
    );
}

fn all_ends(world: &BddWorld) -> Vec<Ends> {
    lines(world).iter().map(ends_of).collect()
}

/// The only line of the fixture is level on the screen.
///
/// # Example
/// `line_fixture::source_is_level(world)`
pub(in crate::steps::sketch) fn source_is_level(world: &BddWorld) {
    let ends = line_tool::ends(world, 0).map(|end| pick::pixel_at(world, end));
    let rise = (ends[0][1] - ends[1][1]).abs();
    assert!(rise <= 1, "source line {ends:?}: expected a level line");
}

/// The newest line goes down on the screen, and it starts at the source line.
///
/// # Example
/// `line_fixture::descends(world)`
pub(in crate::steps::sketch) fn descends(world: &BddWorld) {
    let [from, to] = line_tool::ends(world, newest(world));
    let source = line_tool::ends(world, 0);
    let is_connected = source.iter().any(|end| gap_mm(*end, from) < SHARED_MM);
    assert!(
        is_connected,
        "segment from {from:?}: expected an end of {source:?}"
    );
    let [above, below] = [from, to].map(|end| pick::pixel_at(world, end)[1]);
    assert!(
        below > above,
        "segment from row {above} to row {below}: expected it to go down"
    );
}

/// Start Line at the point of the fixture that no line uses.
///
/// # Example
/// `line_fixture::start_at_free_point(world)`
pub(in crate::steps::sketch) fn start_at_free_point(world: &mut BddWorld) {
    line_draw::start(world);
    let points = line_tool::free_points(world);
    let point = points.first().expect("a free point in the fixture");
    pick::click(world, *point);
    expect::status(world, &["Select end of line"]);
}

/// Select both lines of the sketch in Measure: the newest one first.
///
/// # Example
/// `line_fixture::measure_both(world)`
pub(in crate::steps::sketch) fn measure_both(world: &mut BddWorld) {
    let picks = [1, 0].map(|number| line_tool::curve(world, number));
    measure_tool::select(world, &picks);
}

/// Measure has the rows of the 10 mm line and the 13.544 mm reference.
///
/// # Example
/// `line_fixture::numeric_pair_is_measured(world)`
pub(in crate::steps::sketch) fn numeric_pair_is_measured(world: &BddWorld) {
    let rows = [
        "Length 10.000 mm",
        "Length 13.544 mm",
        "Angle 60.00 deg",
        "Minimum Distance 9.664 mm",
        "Maximum Distance 21.681 mm",
    ];
    measure_tool::reports(world, &rows);
}

/// Select the arc of the fixture in Measure.
///
/// # Example
/// `line_fixture::measure_arc(world)`
pub(in crate::steps::sketch) fn measure_arc(world: &mut BddWorld) {
    measure_tool::select(world, &[Target::ArcNearStart]);
}

/// Measure has the sizes of the retained arc.
///
/// # Example
/// `line_fixture::arc_is_measured(world)`
pub(in crate::steps::sketch) fn arc_is_measured(world: &BddWorld) {
    let rows = [
        "Radius 2.580 mm",
        "Diameter 5.160 mm",
        "Length 4.200 mm",
        "Angle 93.27 deg",
    ];
    measure_tool::reports(world, &rows);
}

/// Measure has the center of the retained arc.
///
/// # Example
/// `line_fixture::arc_center_is_measured(world)`
pub(in crate::steps::sketch) fn arc_center_is_measured(world: &BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 1.203, 38.923) mm"]);
}

/// The lines that were there before the command have the same ends.
///
/// # Example
/// `line_fixture::old_lines_stayed(world)`
pub(in crate::steps::sketch) fn old_lines_stayed(world: &BddWorld) {
    let (before, now) = (noted(world), all_ends(world));
    let is_same =
        |(a, b): (&Ends, &Ends)| gap_mm(a[0], b[0]) < SHARED_MM && gap_mm(a[1], b[1]) < SHARED_MM;
    let stayed = now.len() >= before.len() && before.iter().zip(&now).all(is_same);
    assert!(stayed, "lines: expected {before:?} first, got {now:?}");
}

/// The place where a line of the fixture starts or ends inside another line.
fn junction(world: &BddWorld) -> Place {
    let before = noted(world);
    let places = before.iter().flatten();
    let inside = |at: &Place| before.iter().any(|line| is_inside(*line, *at));
    let found = places.copied().find(inside);
    found.unwrap_or_else(|| panic!("lines {before:?}: expected an end inside another line"))
}

fn is_inside([a, b]: Ends, at: Place) -> bool {
    let (first, second) = (gap_mm(a, at), gap_mm(at, b));
    let is_on_line = first + second - gap_mm(a, b) < SHARED_MM;
    is_on_line && first.min(second) > SHARED_MM
}

/// A line of the fixture starts at an interior point of another line.
///
/// # Example
/// `line_fixture::branch_starts_inside_an_edge(world)`
pub(in crate::steps::sketch) fn branch_starts_inside_an_edge(world: &mut BddWorld) {
    super::rect_shape::note_shape(world);
    junction(world);
    let relations = relation_count(world);
    world.sketch.kv.insert(RELATIONS.into(), relations);
}

/// The newest line starts at the junction, and exactly one point of the sketch is there.
///
/// # Example
/// `line_fixture::shares_the_junction(world)`
pub(in crate::steps::sketch) fn shares_the_junction(world: &BddWorld) {
    let at = junction(world);
    let [from, _] = line_tool::ends(world, newest(world));
    assert!(
        gap_mm(from, at) < SHARED_MM,
        "new line from {from:?}: expected the junction {at:?}"
    );
    // Two separate points at one place would need a relation between them.
    let relations = relation_count(world);
    let before = world.sketch.kv.get(RELATIONS).map(String::as_str);
    let before = before.expect("the relations before the command");
    assert_eq!(relations, before, "relations after the new line at {at:?}");
}

fn relation_count(world: &BddWorld) -> String {
    let args = SketchArgs {
        sketch_index: active_sketch_index(world),
    };
    let client = world.client().expect("wire client");
    let rows = client.sketch().constraints(&args);
    let rows = rows.expect("sketch.constraints").constraints;
    rows.unwrap_or_default().len().to_string()
}

/// The option Heads-Up Display of the sketches is on.
///
/// # Example
/// `line_fixture::hud_is_enabled(world)`
pub(in crate::steps::sketch) fn hud_is_enabled(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let options = client.application().hud_options().expect("HUD options");
    assert!(
        options.enabled,
        "Sketch HUD: expected it on, got {options:?}"
    );
}
