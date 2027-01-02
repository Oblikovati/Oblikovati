// SPDX-License-Identifier: GPL-2.0-only
//! The corners that Fillet rounds in the live window (#4430): where they are, and their arcs.

use super::{
    super::{
        pick::{self, Target},
        primitives_group::rect_shape::{CHANGE_TIME, Ends, Place, ends_of, lines},
        shared_asserts::{active_sketch_entities, entity_points_cm},
        trace,
    },
    common,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};

pub(super) const PANEL: &str = "Fillet";
const RADIUS: &str = "Radius";
/// Two ends at one place, in centimeters.
const SAME_PLACE_CM: f64 = 1.0e-4; // tol:test
/// Sizes in the steps have three decimals, in millimeters.
const ROUNDED_MM: f64 = 6.0e-4; // tol:test
/// A pick on a leg of the T is this far from the junction, in centimeters. The middle of a line
/// is a different target.
const ON_LEG_CM: f64 = 1.3;

fn is_same([ax, ay]: Place, [bx, by]: Place) -> bool {
    (ax - bx).hypot(ay - by) < SAME_PLACE_CM
}

fn line_ends(world: &BddWorld) -> Vec<Ends> {
    lines(world).iter().map(ends_of).collect()
}

/// The first place where the ends of two lines meet.
fn shared_corner(world: &BddWorld) -> Place {
    let ends = line_ends(world);
    let mut places = ends.iter().enumerate().flat_map(|(number, line)| {
        let others = ends[number + 1..].iter().flatten();
        others.filter(|end| line.iter().any(|own| is_same(*own, **end)))
    });
    let corner = places.next();
    *corner.unwrap_or_else(|| panic!("lines {ends:?}: expected two with a shared end"))
}

/// The radii of all arcs in millimeters, and the ends of each arc.
fn arcs(world: &BddWorld) -> Vec<(f64, Vec<Place>)> {
    let rows = active_sketch_entities(world).into_iter();
    let arcs = rows.filter(|row| row.kind == "arc");
    // The first point of an arc is its center.
    let parts = arcs.map(|arc| (arc.radius * 10.0, entity_points_cm(&arc).split_off(1)));
    parts.collect()
}

/// The sketch has exactly the arcs of `radii` in millimeters, in rising order, and each arc
/// connects the ends of two lines: both legs of the corner are trimmed.
///
/// # Example
/// `fillet_corner::are_rounded(world, &[1.0, 2.0])`
pub(super) fn are_rounded(world: &BddWorld, radii: &[f64]) {
    has_arcs(world, radii, |line, at| {
        line.iter().any(|end| is_same(*end, at))
    });
}

/// As `are_rounded`, for a corner at a line that goes on: the arc ends on this line.
///
/// # Example
/// `fillet_corner::are_rounded_beside_line(world, &[2.0, 2.0])`
pub(super) fn are_rounded_beside_line(world: &BddWorld, radii: &[f64]) {
    has_arcs(world, radii, |[a, b], at| {
        let detour = (at[0] - a[0]).hypot(at[1] - a[1]) + (b[0] - at[0]).hypot(b[1] - at[1]);
        detour - (b[0] - a[0]).hypot(b[1] - a[1]) < SAME_PLACE_CM
    });
}

fn has_arcs(world: &BddWorld, radii: &[f64], joins: fn(Ends, Place) -> bool) {
    let settled = wait_for(CHANGE_TIME, || {
        let mut found = arcs(world);
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let lines = line_ends(world);
        let is_joined = |at: &Place| lines.iter().any(|line| joins(*line, *at));
        let same = |((found, places), wanted): (&(f64, Vec<Place>), &f64)| {
            (found - wanted).abs() < ROUNDED_MM && places.iter().all(is_joined)
        };
        (found.len() == radii.len() && found.iter().zip(radii).all(same)).then_some(())
    });
    assert!(
        settled.is_some(),
        "fillets: expected {radii:?} mm between two lines, got arcs {:?} and lines {:?}",
        arcs(world),
        line_ends(world)
    );
}

/// The last undo brought back the corner of two lines, and no arc is there.
///
/// # Example
/// `fillet_corner::is_square_again(world)`
pub(super) fn is_square_again(world: &BddWorld) {
    trace::is_reverted(world);
    are_rounded(world, &[]);
    shared_corner(world);
}

/// Start Fillet and type its radius.
///
/// # Example
/// `fillet_corner::open_with_radius(world, "2")`
pub(super) fn open_with_radius(world: &mut BddWorld, radius: &str) {
    common::invoke_tool(world, "Sketch.Fillet");
    expect::panel_open(world, &[PANEL], true);
    common::click_ui(world, RADIUS);
    super::super::primitives_group::rect_tool::replace_all(world, radius);
    expect::field_value(world, RADIUS, radius);
}

/// Click the point where two lines meet. The open Fillet rounds this corner.
///
/// # Example
/// `fillet_corner::click_shared(world)`
pub(super) fn click_shared(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let before = arcs(world).len();
    let corner = shared_corner(world);
    pick::click(world, Target::At(corner));
    let rounded = wait_for(CHANGE_TIME, || (arcs(world).len() > before).then_some(()));
    assert!(
        rounded.is_some(),
        "corner {corner:?} (cm): expected an arc after a click"
    );
}

/// The horizontal line and the vertical line of a T: one line starts on the middle of the other.
///
/// # Example
/// `let [across, up] = fillet_corner::t_junction(world);`
pub(super) fn t_junction(world: &BddWorld) -> [Ends; 2] {
    let ends = line_ends(world);
    let middle = |[a, b]: Ends| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let pairs = ends
        .iter()
        .flat_map(|across| ends.iter().map(move |up| [*across, *up]));
    let mut found = pairs.filter(|[across, up]| is_same(middle(*across), up[0]));
    let junction = found.next();
    junction.unwrap_or_else(|| panic!("lines {ends:?}: expected a T junction"))
}

/// Click the right leg of the T, and then its upper leg.
///
/// # Example
/// `fillet_corner::click_t_legs(world)`
pub(super) fn click_t_legs(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let [_, [junction, _]] = t_junction(world);
    let right = [junction[0] + ON_LEG_CM, junction[1]];
    let upper = [junction[0], junction[1] + ON_LEG_CM];
    pick::click(world, Target::At(right));
    pick::click(world, Target::At(upper));
}

/// Draw a rectangle to the left of and below the other geometry.
///
/// # Example
/// `fillet_corner::draw_separate_rectangle(world)`
pub(super) fn draw_separate_rectangle(world: &mut BddWorld) {
    let before = line_ends(world).len();
    common::invoke_tool(world, "Sketch.Rectangle");
    pick::look_at_area(world, [-3.0; 2], 3.0);
    for corner in [[-3.6, -3.4], [-2.5, -2.7]] {
        pick::click(world, Target::At(corner));
    }
    super::super::primitives_group::rect_tool::leave(world);
    let after = line_ends(world).len();
    assert_eq!(after, before + 4, "lines after a rectangle");
}
