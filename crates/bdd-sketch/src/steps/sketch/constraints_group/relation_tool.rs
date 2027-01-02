// SPDX-License-Identifier: GPL-2.0-only
//! The geometric relation commands in the live window (#4430). Each relation comes from clicks on
//! the curves, and the marks in the view show it. No relation comes from the API.

use super::{common, relation_flow};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared::active_sketch_index;
use crate::steps::sketch::shared_asserts::{active_sketch_entities, entity_points_cm};
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
use crate::steps::sketch::{assertions, relation_checks, trace, widget_state};
use crate::world::BddWorld;

/// Places on the line, as parts of its length, for a check of its color. A menu can cover all but
/// the ends.
const BESIDE_MARK: [f64; 6] = [0.15, 0.85, 0.05, 0.95, 0.02, 0.98];
const FIRST_PROMPT: &str = "Select sketch entities to constrain";
const SECOND_PROMPT: &str = "Select the next entity";
/// From the center of an ellipse to a place on its boundary, away from the ends of its axes, in
/// centimeters. The contract gives only the center, thus each fixture has its own place.
pub(super) const ON_OBLIQUE_ELLIPSE: [f64; 2] = [-0.7133, -0.0297];
/// The place on the free ellipse of the Parallel fixture.
pub(super) const ON_FREE_ELLIPSE: [f64; 2] = [-0.8964, -0.0503];
/// The place on that ellipse when its major axis is vertical.
pub(super) const ON_UPRIGHT_ELLIPSE: [f64; 2] = [-0.4596, -0.7713];
/// The place on an ellipse of the same size when its major axis is horizontal.
pub(super) const ON_LEVEL_ELLIPSE: [f64; 2] = [-0.7713, -0.4596];

/// Start the relation command `tool`, and see that it asks for the first curve.
///
/// # Example
/// `relation_tool::open(world, "Tangent")`
pub(super) fn open(world: &mut BddWorld, tool: &str) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, &format!("Sketch.{tool}"));
    asks_first(world);
}

/// Start the command `tool`, and click each of `targets`.
///
/// # Example
/// `relation_tool::select(world, "Tangent", &[line, Target::CirclePerimeter])`
pub(super) fn select(world: &mut BddWorld, tool: &str, targets: &[Target]) {
    open(world, tool);
    for target in targets {
        pick::click(world, *target);
    }
}

/// Start the command `tool`, click both curves, and see the new relation. End the command.
///
/// # Example
/// `relation_tool::apply(world, "Tangent", [line, Target::CirclePerimeter])`
pub(super) fn apply(world: &mut BddWorld, tool: &str, targets: [Target; 2]) {
    select(world, tool, &targets);
    relation_checks::relation_count(world, &tool.to_lowercase(), 1);
    round_tool::leave(world);
}

/// The command asks for the first curve.
///
/// # Example
/// `relation_tool::asks_first(world)`
pub(super) fn asks_first(world: &BddWorld) {
    expect::status(world, &[FIRST_PROMPT]);
}

/// The command has one curve and asks for the other one.
///
/// # Example
/// `relation_tool::asks_second(world)`
pub(super) fn asks_second(world: &BddWorld) {
    expect::status(world, &[SECOND_PROMPT]);
}

/// The new relation shows `count` marks, without a key from the user.
///
/// # Example
/// `relation_tool::marks_appear(world, "Parallel", 2)`
pub(super) fn marks_appear(world: &BddWorld, tool: &str, count: usize) {
    relation_checks::relation_count(world, tool, 1);
    widget_state::label_count(world, &mark(tool), count);
}

/// Click Cancel in the Create Constraint question, and see it close. A key goes to the question while
/// it is open.
///
/// # Example
/// `relation_tool::cancel_question(world)`
pub(super) fn cancel_question(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
    expect::text_absent(world, &["Create Constraint"]);
}

/// Press F8, and see `count` marks of the relation `tool`.
///
/// # Example
/// `relation_tool::marks_are_shown(world, "Parallel", 2)`
pub(super) fn marks_are_shown(world: &mut BddWorld, tool: &str, count: usize) {
    common::tap_key_step(world, "F8");
    relation_flow::marks_are(world, tool, count);
}

/// No mark of the relation `tool` is in the view when all marks are on.
///
/// # Example
/// `relation_tool::marks_are_gone(world, "Parallel")`
pub(super) fn marks_are_gone(world: &mut BddWorld, tool: &str) {
    marks_are_shown(world, tool, 0);
    relation_checks::relation_count(world, &tool.to_lowercase(), 0);
}

/// Show the marks, and right-click the first one of the relation `tool`.
///
/// # Example
/// `relation_tool::open_mark_menu(world, "Tangent")`
pub(super) fn open_mark_menu(world: &mut BddWorld, tool: &str) {
    common::tap_key_step(world, "F8");
    pick::right_click_clearest_glyph(world, &mark(tool));
    expect::menu_open(world, true);
}

/// Show the marks in the present view, and right-click the first one of the relation `tool`.
///
/// # Example
/// `relation_tool::right_click_mark(world, "Horizontal")`
pub(super) fn right_click_mark(world: &mut BddWorld, tool: &str) {
    common::tap_key_step(world, "F8");
    pick::right_click_glyph(world, &mark(tool), None);
    expect::menu_open(world, true);
}

/// The marks of the relation `tool` have the state of a selected object, and the curves at
/// `targets` have the color of the selection.
///
/// # Example
/// `relation_tool::is_highlighted(world, "Tangent", &[line])`
pub(super) fn is_highlighted(world: &mut BddWorld, tool: &str, targets: &[Target]) {
    expect::widget_checked(world, &[&mark(tool)], true);
    for target in targets {
        pick::target_has_selection_color(world, *target, true);
    }
}

/// A place on the first line that no menu and no cue covers.
///
/// # Example
/// `relation_tool::beside_mark(world)`
pub(super) fn beside_mark(world: &BddWorld) -> Target {
    beside_mark_of(world, 0)
}

/// A place on the line `number` that no menu and no cue covers.
///
/// # Example
/// `relation_tool::beside_mark_of(world, 1)`
pub(super) fn beside_mark_of(world: &BddWorld, number: usize) -> Target {
    let [from, to] = line_tool::ends(world, number);
    let along = |part: f64| [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part);
    let areas = covered_areas(world);
    let mut places = BESIDE_MARK.map(along).into_iter();
    let free = places.find(|at| !is_covered(&areas, pick::pixel_at(world, *at)));
    Target::At(
        free.unwrap_or_else(|| panic!("line {number}: expected a place that no menu covers")),
    )
}

/// The line has one relation, "Parallel" or "Perpendicular", with the axis of the ellipse.
///
/// # Example
/// `relation_tool::one_alignment(world)`
pub(super) fn one_alignment(world: &BddWorld) {
    let rows = assertions::sketch_constraints(world, active_sketch_index(world));
    let aligned = |kind: &str| kind == "parallel" || kind == "perpendicular";
    let count = rows.iter().filter(|row| aligned(&row.kind)).count();
    assert_eq!(count, 1, "relations: expected one alignment in {rows:?}");
}

/// Choose Delete in the open menu of a mark.
///
/// # Example
/// `relation_tool::delete(world)`
pub(super) fn delete(world: &mut BddWorld) {
    trace::note_start(world);
    annotation::choose_row(world, "Delete");
}

/// Take the last edit back, see that the marks of `tool` change, and do the edit again.
/// `marks` are the counts after Undo and after Redo. F8 is an edit of the document, thus this
/// function does not press it between Undo and Redo.
///
/// # Example
/// `relation_tool::undo_and_redo(world, "Tangent", [0, 1])`
pub(super) fn undo_and_redo(world: &mut BddWorld, tool: &str, marks: [usize; 2]) {
    let [undone, redone] = marks.map(|count| usize::from(count > 0));
    common::undo_step(world);
    relation_checks::relation_count(world, tool, undone);
    common::redo_step(world);
    relation_checks::relation_count(world, tool, redone);
    marks_are_shown(world, tool, marks[1]);
}

/// The first line and a place on the boundary of the first ellipse, as the user clicks them.
///
/// # Example
/// `relation_tool::line_and_ellipse(world, relation_tool::ON_FREE_ELLIPSE)`
pub(super) fn line_and_ellipse(world: &BddWorld, on_ellipse: [f64; 2]) -> [Target; 2] {
    let [x, y] = center_of(world, "ellipse");
    let boundary = Target::At([x + on_ellipse[0], y + on_ellipse[1]]);
    [line_tool::curve(world, 0), boundary]
}

/// The center of the first curve of the wire kind `kind`, in centimeters.
///
/// # Example
/// `relation_tool::center_of(world, "ellipse")`
pub(super) fn center_of(world: &BddWorld, kind: &str) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let row = rows.iter().find(|row| row.kind == kind);
    let center = row.and_then(|row| entity_points_cm(row).first().copied());
    center.unwrap_or_else(|| panic!("sketch: expected the center of a {kind:?}, got {rows:?}"))
}

/// The first line and the outline of the first circle, as the user clicks them.
///
/// # Example
/// `relation_tool::line_and_circle(world)`
pub(super) fn line_and_circle(world: &BddWorld) -> [Target; 2] {
    let line = line_tool::curve(world, 0);
    [line, Target::CirclePerimeter]
}

/// The centers of the circles of the sketch, in centimeters.
///
/// # Example
/// `relation_tool::circle_centers(world)[1]`
pub(super) fn circle_centers(world: &BddWorld) -> Vec<[f64; 2]> {
    let rows = active_sketch_entities(world);
    let circles = rows.iter().filter(|row| row.kind == "circle");
    let center = |row| entity_points_cm(row).first().copied();
    circles.filter_map(center).collect()
}

fn mark(tool: &str) -> String {
    format!("{tool} constraint")
}

/// The scenario state has the row that a step found in the open menu.
const OFFERED_ROW: &str = "offered_menu_row";

/// Remember the row of the open menu that the next step calls "it" or "that command".
///
/// # Example
/// `relation_tool::note_offered_row(world, "Delete Coincident Constraint")`
pub(super) fn note_offered_row(world: &mut BddWorld, row: &str) {
    world.sketch.kv.insert(OFFERED_ROW.into(), row.into());
}

/// Click the row that the last step found in the open menu.
///
/// # Example
/// `relation_tool::choose_offered_row(world)`
pub(super) fn choose_offered_row(world: &mut BddWorld) {
    let row = world.sketch.kv.remove(OFFERED_ROW);
    common::click_ui(
        world,
        &row.expect("menu: expected an earlier step that finds the row"),
    );
}
