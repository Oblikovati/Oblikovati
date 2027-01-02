// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension tool on the angle between two lines in the live window (#4430).

use super::super::pick::{self, Target};
use super::{annotation, line_tool, ops::fetch_active_dimensions, round_tool};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

const LABEL_TIME: Duration = Duration::from_millis(3000);
/// The view writes an angle with two decimals.
const ROUNDED_DEGREES: f64 = 0.0051;

/// The two lines of the fixtures, away from their ends.
///
/// # Example
/// `line_tool::select(world, &angle_tool::both_lines(world))`
pub(in crate::steps::sketch) fn both_lines(world: &BddWorld) -> [Target; 2] {
    [1, 0].map(|number| line_tool::curve(world, number))
}

/// Select both lines and click a free place for the text in the sector of `degrees`.
///
/// # Example
/// `angle_tool::place(world, 145.33)`
pub(super) fn place(world: &mut BddWorld, degrees: f64) {
    let lines = both_lines(world);
    line_tool::select(world, &lines);
    annotation::note_shape(world);
    pick::click(world, Target::Sector(degrees));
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
