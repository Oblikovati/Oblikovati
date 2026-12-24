// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension tool on the angle between two lines in the live window (#4430).

use super::super::pick::{self, Target};
use super::{annotation, line_tool, ops::fetch_active_dimensions, round_tool};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

type Place = [f64; 2];

/// Two sectors differ by much more than this.
const SECTOR_DEGREES: f64 = 0.1;
const LABEL_TIME: Duration = Duration::from_millis(3000);
/// The view writes an angle with two decimals.
const ROUNDED_DEGREES: f64 = 0.0051;

/// The two lines of the fixtures, away from their ends.
///
/// # Example
/// `line_tool::select(world, &angle_tool::both_lines(world))`
pub(super) fn both_lines(world: &BddWorld) -> [Target; 2] {
    [1, 0].map(|number| line_tool::curve(world, number))
}

/// Select both lines and click a place for the text in the sector of `degrees`.
///
/// # Example
/// `angle_tool::place(world, 145.33)`
pub(super) fn place(world: &mut BddWorld, degrees: f64) {
    let lines = both_lines(world);
    line_tool::select(world, &lines);
    annotation::note_shape(world);
    let at = in_sector(world, degrees);
    pick::click(world, at);
}

/// A place in the middle of the sector of `degrees`, on the side of the two lines.
///
/// # Example
/// `pick::hover(world, angle_tool::in_sector(world, 34.67))`
pub(super) fn in_sector(world: &BddWorld, degrees: f64) -> Target {
    let [first, second] = [0, 1].map(|number| line_tool::ends(world, number));
    let (corner, [u, v]) = crossing(first, second);
    let between = (u[0] * v[0] + u[1] * v[1])
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();
    let side = if (between - degrees).abs() < SECTOR_DEGREES {
        1.0
    } else {
        -1.0
    };
    let way = [side * u[0] + v[0], side * u[1] + v[1]];
    let middle = [0, 1].map(|axis| {
        let all = first[0][axis] + first[1][axis] + second[0][axis] + second[1][axis];
        all / 4.0 - corner[axis]
    });
    let toward = (way[0] * middle[0] + way[1] * middle[1]).signum();
    // Half of the way to the lines keeps the place in the view.
    let reach = 0.5 * middle[0].hypot(middle[1]) / way[0].hypot(way[1]) * toward;
    Target::At([0, 1].map(|axis| corner[axis] + way[axis] * reach))
}

/// The place where the lines cross, and their directions.
fn crossing(first: [Place; 2], second: [Place; 2]) -> (Place, [Place; 2]) {
    let [u, v] = [first, second].map(|[a, b]| {
        let along = [b[0] - a[0], b[1] - a[1]];
        along.map(|part| part / along[0].hypot(along[1]))
    });
    let cross = |a: Place, b: Place| a[0] * b[1] - a[1] * b[0];
    let gap = [second[0][0] - first[0][0], second[0][1] - first[0][1]];
    let part = cross(gap, v) / cross(u, v);
    ([0, 1].map(|axis| first[0][axis] + part * u[axis]), [u, v])
}

fn find(world: &BddWorld, degrees: f64) -> Option<String> {
    let nodes = world.query_widgets().ok()?;
    // The value of a dimension text has the unit, and its name is only the number.
    let has_sign = |node: &A11yNode| {
        [&node.name, &node.value]
            .iter()
            .any(|t| t.contains('\u{00B0}'))
    };
    let fits = |name: &str| {
        let number = annotation::plain_text(name).parse::<f64>();
        number.is_ok_and(|n| (n - degrees).abs() < ROUNDED_DEGREES)
    };
    let found = nodes
        .iter()
        .find(|node| has_sign(node) && fits(&node.name))?;
    Some(annotation::plain_text(&found.name).to_owned())
}

/// The text of the angle `degrees` as the view writes it.
///
/// # Example
/// `angle_tool::text(world, 145.33)`
pub(super) fn text(world: &BddWorld, degrees: f64) -> String {
    let found = wait_for(LABEL_TIME, || find(world, degrees));
    found.unwrap_or_else(|| panic!("angle {degrees}: expected its text in the view"))
}

/// The view does not show the angle `degrees`.
///
/// # Example
/// `angle_tool::absent(world, 120.0)`
pub(super) fn absent(world: &BddWorld, degrees: f64) {
    let gone = wait_for(LABEL_TIME, || find(world, degrees).is_none().then_some(()));
    assert!(gone.is_some(), "angle {degrees}: expected no such text");
}

/// The view shows the angle `degrees`, and the lines are not where they were.
///
/// # Example
/// `angle_tool::turned_to(world, 30.0)`
pub(super) fn turned_to(world: &BddWorld, degrees: f64) {
    round_tool::editor_closed(world);
    text(world, degrees);
    annotation::shape_changed(world);
}

/// Start General Dimension and open the editor of the angle `degrees`.
///
/// # Example
/// `angle_tool::reopen(world, 145.33)`
pub(super) fn reopen(world: &mut BddWorld, degrees: f64) {
    let shown = text(world, degrees);
    annotation::note_shape(world);
    round_tool::reopen(world, &shown);
}

/// No angle is in the view or in the sketch, and both lines are.
///
/// # Example
/// `angle_tool::only_lines(world)`
pub(super) fn only_lines(world: &BddWorld) {
    let count = || fetch_active_dimensions(world).len();
    let gone = wait_for(LABEL_TIME, || {
        (round_tool::numbers_in_view(world) == count()).then_some(())
    });
    assert!(gone.is_some(), "expected no text without its dimension");
    let sizes = fetch_active_dimensions(world);
    let angle = sizes.iter().find(|size| size.kind == "angle");
    assert!(angle.is_none(), "expected no angle, got {angle:?}");
    expect::sketch_has(world, "line", 2);
}
