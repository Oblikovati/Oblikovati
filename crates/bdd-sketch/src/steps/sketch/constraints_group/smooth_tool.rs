// SPDX-License-Identifier: GPL-2.0-only
//! The Smooth command in the live window (#4430): the two curves that meet, and clicks on them.

use super::{common, relation_flow, relation_tool};
use crate::steps::drawing::frame_probe::green_points;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared::unfold_tool;
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::steps::sketch::trace;
use crate::wait::wait_for;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

type Place = [f64; 2];

pub(super) const TOOL: &str = "Smooth";
/// The accessible name of the ribbon button and the first line of its tip.
pub(super) const LABEL: &str = "Smooth (G2)";
/// Two curve ends nearer than this, in centimeters, are one join.
const JOIN_CM: f64 = 1.0e-4; // tol:test
/// A join that turns more than this has a visible corner.
const CORNER_DEGREES: f64 = 0.5; // tol:test
/// The marks at the join are at one place, and each click selects the next one.
const MARKS_AT_JOIN: usize = 3;
const SELECT_TIME: Duration = Duration::from_millis(600);
/// A mark is at most this number of pixels from its point.
const MARK_PIXELS: f64 = 40.0;
const COMB_TIME: Duration = Duration::from_secs(4);
/// The comb has more green points than this; the marks of the view have fewer.
const COMB_POINTS: usize = 60;
/// The vertical axis of the sketch is green, thus the area starts beside it, in pixels.
const AXIS: i16 = 4;
/// The comb goes this number of pixels over the spline.
const COMB_ROOM: i16 = 60;
/// The view is this number of times as large as the two curves.
const VIEW: f64 = 1.8;
/// This view leaves the free ends of the curves beside the menu of the mark.
const MENU_VIEW: f64 = 0.66;

/// The first curve and the second one: two splines that meet, or a line or an arc and the spline
/// at its end.
///
/// # Example
/// `smooth_tool::curves(world)[1].kind == "spline"`
pub(super) fn curves(world: &BddWorld) -> [SketchEntityInfo; 2] {
    let rows = active_sketch_entities(world);
    let of_kind = |kind: &'static str| rows.iter().filter(move |row| row.kind == kind);
    let first = ["spline", "arc", "line"].into_iter().flat_map(of_kind);
    let mut pairs = first.flat_map(|row| of_kind("spline").map(move |other| [row, other]));
    let pair = pairs.find(|[row, other]| row.id != other.id && meet(row, other));
    let pair = pair.unwrap_or_else(|| panic!("sketch: expected a spline at a curve, got {rows:?}"));
    pair.map(Clone::clone)
}

fn meet(first: &SketchEntityInfo, second: &SketchEntityInfo) -> bool {
    let others = ends(second);
    let near = |end: &Place| others.iter().any(|other| distance(*end, *other) < JOIN_CM);
    ends(first).iter().any(near)
}

fn ends(row: &SketchEntityInfo) -> [Place; 2] {
    let points = entity_points_cm(row);
    match (row.kind.as_str(), points.as_slice()) {
        ("arc", [_, start, end]) => [*start, *end],
        (_, [first, .., last]) => [*first, *last],
        _ => panic!("curve {row:?}: expected two ends"),
    }
}

/// A place on each of the two curves, away from their points.
///
/// # Example
/// `smooth_tool::targets(world)`
pub(super) fn targets(world: &BddWorld) -> [Target; 2] {
    curves(world).map(|row| match row.kind.as_str() {
        "arc" => Target::Arc,
        _ => Target::At(inside(&entity_points_cm(&row))),
    })
}

/// A place near the free end of each curve. The menu of the mark at the join does not cover it.
///
/// # Example
/// `smooth_tool::far_targets(world)`
pub(super) fn far_targets(world: &BddWorld) -> [Target; 2] {
    let [first, second] = curves(world).map(|row| entity_points_cm(&row));
    [along(&first, 0.05), along(&second, 0.95)].map(Target::At)
}

/// The middle of a line, or a place before the second fit point of a chord-length spline.
fn inside(points: &[Place]) -> Place {
    let station = match *points {
        [from, middle, to] => {
            distance(from, middle) / (distance(from, middle) + distance(middle, to))
        }
        _ => 1.0,
    };
    along(points, station / 2.0)
}

/// The place at the part `at` of a line or of a chord-length spline with three fit points.
fn along(points: &[Place], at: f64) -> Place {
    let blend = |parts: [f64; 3], of: [Place; 3]| {
        [0, 1].map(|axis| (0..3).map(|index| parts[index] * of[index][axis]).sum())
    };
    match *points {
        [from, to] => blend([1.0 - at, at, 0.0], [from, to, to]),
        [from, middle, to] => {
            let chords = [distance(from, middle), distance(middle, to)];
            let station = chords[0] / (chords[0] + chords[1]);
            let start = (at - station) * (at - 1.0) / station;
            let second = at * (at - 1.0) / (station * (station - 1.0));
            let end = at * (at - station) / (1.0 - station);
            blend([start, second, end], [from, middle, to])
        }
        _ => panic!("curve {points:?}: expected two ends or three fit points"),
    }
}

/// Put both curves into the view.
///
/// # Example
/// `smooth_tool::look(world)`
pub(super) fn look(world: &mut BddWorld) {
    look_from(world, VIEW);
}

fn look_from(world: &mut BddWorld, view: f64) {
    let places: Vec<Place> = curves(world).iter().flat_map(entity_points_cm).collect();
    let side = |pick: fn(f64, f64) -> f64, axis: usize| {
        places
            .iter()
            .map(|at| at[axis])
            .reduce(pick)
            .expect("curve points")
    };
    let sides = [0, 1].map(|axis| [side(f64::min, axis), side(f64::max, axis)]);
    let size = sides.map(|[low, high]| high - low);
    let middle = sides.map(|[low, high]| (low + high) / 2.0);
    pick::look_at_area(world, middle, size[0].max(size[1]) * view);
}

/// Start the command, and click `count` of the two curves.
///
/// # Example
/// `smooth_tool::select(world, 1)`
pub(super) fn select(world: &mut BddWorld, count: usize) {
    common::invoke_tool(world, "Sketch.Smooth");
    // The start of the command shows the full sketch. Other geometry can be far from the curves.
    look(world);
    let targets = targets(world);
    relation_tool::asks_first(world);
    for target in &targets[..count] {
        pick::click(world, *target);
    }
}

/// Start the command, click both curves, and see one Smooth relation. The command stays active.
///
/// # Example
/// `smooth_tool::relate(world)`
pub(super) fn relate(world: &mut BddWorld) {
    select(world, 2);
    is_related(world);
}

/// The sketch has one Smooth relation, and the view shows its mark.
///
/// # Example
/// `smooth_tool::is_related(world)`
pub(super) fn is_related(world: &mut BddWorld) {
    relation_flow::has(world, TOOL, 1);
    relation_flow::note_made(world, TOOL, 1);
    relation_flow::mark_is_there(world, TOOL, true);
}

/// The curves are smooth at the join: curve `moved` of the pair has a new shape, and the other one
/// is in its place.
///
/// # Example
/// `smooth_tool::is_smooth(world, 1)`
pub(super) fn is_smooth(world: &BddWorld, moved: usize) {
    has_corner(world, false);
    reshapes(world, moved, true);
    reshapes(world, 1 - moved, false);
}

/// As [`relate`], and end the command.
///
/// # Example
/// `smooth_tool::relate_and_leave(world)`
pub(super) fn relate_and_leave(world: &mut BddWorld) {
    relate(world);
    round_tool::leave(world);
}

/// The curve `index` of the pair has another shape than at the start of the command, or the same
/// one. The curves keep their join in both cases.
///
/// # Example
/// `smooth_tool::reshapes(world, 1, true)`
pub(super) fn reshapes(world: &BddWorld, index: usize, changed: bool) {
    let row = &curves(world)[index];
    let now = entity_points_cm(row);
    let before = trace::start(world).into_iter();
    let mut same_kind = before.filter(|shape| shape.kind == row.kind);
    let is_same = same_kind.any(|shape| {
        let mut pairs = shape.points.iter().zip(&now);
        pairs.all(|(old, new)| distance(*old, *new) < trace::SAME_CM)
    });
    assert_eq!(!is_same, changed, "curve {index} is changed, now {now:?}");
}

/// The two curves had a corner at their join: they do not leave it in opposite directions.
///
/// # Example
/// `smooth_tool::has_corner(world, true)`
pub(super) fn has_corner(world: &BddWorld, corner: bool) {
    let pair = curves(world);
    let of_second = ends(&pair[1]);
    let near = |end: &Place| {
        of_second
            .iter()
            .any(|other| distance(*end, *other) < JOIN_CM)
    };
    let join = ends(&pair[0]).into_iter().find(near).expect("a join");
    let [first, second] = [&pair[0], &pair[1]].map(|row| direction_from(row, join));
    let turn = (first - second).cos().clamp(-1.0, 1.0).acos().to_degrees();
    let turn = 180.0 - turn;
    assert_eq!(
        turn > CORNER_DEGREES,
        corner,
        "join {join:?}: it turns {turn} degrees"
    );
}

/// The angle of the direction in which the curve leaves the place `join`.
fn direction_from(row: &SketchEntityInfo, join: Place) -> f64 {
    let mut points = entity_points_cm(row);
    let is_far = |at: Place| distance(at, join) > JOIN_CM;
    if row.kind == "arc" {
        let far_end = ends(row).into_iter().find(|end| is_far(*end));
        return arc_direction(points[0], join, far_end.expect("an open arc"));
    }
    if is_far(points[0]) {
        points.reverse();
    }
    let to = first_step(&points);
    (to[1] - points[0][1]).atan2(to[0] - points[0][0])
}

/// The direction in which an arc below a half turn leaves its end `join`: at a right angle to the
/// radius, on the side of its other end.
fn arc_direction(center: Place, join: Place, other: Place) -> f64 {
    let along = [center[1] - join[1], join[0] - center[0]];
    let ahead = along[0] * (other[0] - join[0]) + along[1] * (other[1] - join[1]);
    (along[1] * ahead).atan2(along[0] * ahead)
}

/// A place in the direction of the start tangent of a line or of a spline with three fit points.
fn first_step(points: &[Place]) -> Place {
    let [from, middle, to] = *points else {
        return points[1];
    };
    let chords = [distance(from, middle), distance(middle, to)];
    let station = chords[0] / (chords[0] + chords[1]);
    let shares = [
        1.0 / (station * (1.0 - station)),
        -station / (1.0 - station),
    ];
    [0, 1].map(|axis| {
        let steps = [middle, to].map(|at| at[axis] - from[axis]);
        from[axis] + steps[0] * shares[0] + steps[1] * shares[1]
    })
}

/// The command asks for the first curve again, and no question is open.
///
/// # Example
/// `smooth_tool::asks_again(world)`
pub(super) fn asks_again(world: &BddWorld) {
    expect::text_absent(world, &["Create Constraint"]);
    relation_tool::asks_first(world);
}

/// Move the pointer to the button in the ribbon, and see the tip with `texts`.
///
/// # Example
/// `smooth_tool::hover_button(world)`
pub(super) fn hover_button(world: &mut BddWorld) {
    unfold_tool(world, "Constrain", LABEL);
    let shown = world.hover_widget(LABEL);
    shown.unwrap_or_else(|cause| panic!("{LABEL:?} in the ribbon: {cause}"));
}

/// Show the mark, and right-click it. The view has space for the menu.
///
/// # Example
/// `smooth_tool::open_mark_menu(world)`
pub(super) fn open_mark_menu(world: &mut BddWorld) {
    let mark = format!("{TOOL} constraint");
    common::tap_key_step(world, "F8");
    look_from(world, MENU_VIEW);
    for _ in 0..MARKS_AT_JOIN {
        pick::click_glyph(world, &mark, None);
        if is_selected(world, &mark) {
            break;
        }
    }
    expect::widget_checked(world, &[&mark], true);
    pick::right_click_glyph(world, &mark, None);
    expect::menu_open(world, true);
}

fn is_selected(world: &BddWorld, mark: &str) -> bool {
    let checked = || {
        let nodes = world.query_widgets().ok()?;
        let mut marks = nodes.iter().filter(|node| node.name == mark);
        marks.any(|node| node.checked).then_some(())
    };
    wait_for(SELECT_TIME, checked).is_some()
}

/// Each fit point of both curves shows the mark of Fix.
///
/// # Example
/// `smooth_tool::fit_points_are_fixed(world)`
pub(super) fn fit_points_are_fixed(world: &BddWorld) {
    let rows = curves(world);
    let points: Vec<Place> = rows.iter().flat_map(entity_points_cm).collect();
    let nodes = world.query_widgets().expect("query widgets");
    let marks = nodes.iter().filter(|node| node.name == "Fix constraint");
    let marks: Vec<_> = marks.filter_map(|node| node.center()).collect();
    for (point, at) in points.iter().zip(pick::pixels_at(world, &points)) {
        let at = at.map(f64::from);
        let is_near = |mark: &[i16; 2]| distance(mark.map(f64::from), at) < MARK_PIXELS;
        let found = marks.iter().any(is_near);
        assert!(
            found,
            "fit point {point:?}: expected the mark Fix, got marks at {marks:?}"
        );
    }
}

/// Right-click the spline of the pair; its menu opens.
///
/// # Example
/// `smooth_tool::open_spline_menu(world)`
pub(super) fn open_spline_menu(world: &mut BddWorld) {
    let [_, spline] = targets(world);
    pick::right_click(world, spline);
    expect::text_shown(world, &["Display Curvature"]);
}

/// The view shows a green curvature comb beside the curves, or it shows none.
///
/// # Example
/// `smooth_tool::has_comb(world, true)`
pub(super) fn has_comb(world: &mut BddWorld, shown: bool) {
    let area = bounds_on_screen(world);
    let mut last = 0;
    let settled = wait_for(COMB_TIME, || {
        last = green_points(world, area).len();
        ((last > COMB_POINTS) == shown).then_some(())
    });
    assert!(
        settled.is_some(),
        "comb: expected it = {shown}, got {last} green points"
    );
}

/// The area of the spline on the screen, without the axes of the sketch.
fn bounds_on_screen(world: &BddWorld) -> [i16; 4] {
    let [_, spline] = curves(world);
    let pixels = pick::pixels_at(world, &entity_points_cm(&spline));
    let side = |axis: usize| {
        let along = pixels.iter().map(|at| at[axis]);
        (
            along.clone().min().expect("points"),
            along.max().expect("points"),
        )
    };
    let [(left, right), (top, bottom)] = [side(0), side(1)];
    [
        left + AXIS,
        top - COMB_ROOM,
        right - left - AXIS,
        bottom - top + 2 * COMB_ROOM,
    ]
}

#[cfg(test)]
mod tests {
    use super::{arc_direction, first_step, inside};

    #[test]
    fn an_arc_leaves_its_end_at_a_right_angle_to_the_radius() {
        let up = arc_direction([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]);
        assert_eq!(up, std::f64::consts::FRAC_PI_2);
        let down = arc_direction([0.0, 0.0], [1.0, 0.0], [0.0, -1.0]);
        assert_eq!(down, -std::f64::consts::FRAC_PI_2);
    }

    #[test]
    fn a_place_inside_is_on_the_curve() {
        assert_eq!(inside(&[[0.0, 0.0], [2.0, 4.0]]), [1.0, 2.0]);
        // Equal chords: a parabola with its top at the second point.
        assert_eq!(inside(&[[-2.0, 0.0], [0.0, 2.0], [2.0, 0.0]]), [-1.0, 1.5]);
    }

    #[test]
    fn a_parabola_starts_in_the_direction_of_its_tangent() {
        assert_eq!(
            first_step(&[[-2.0, 0.0], [0.0, 2.0], [2.0, 0.0]]),
            [2.0, 8.0]
        );
        assert_eq!(first_step(&[[0.0, 0.0], [2.0, 4.0]]), [2.0, 4.0]);
    }
}
