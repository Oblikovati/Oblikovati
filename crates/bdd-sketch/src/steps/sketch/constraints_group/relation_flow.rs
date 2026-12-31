// SPDX-License-Identifier: GPL-2.0-only
//! The relation commands of one sketch from the first click to Undo and Redo (#4430). The mouse
//! selects all geometry, and each check reads the live sketch or the live view.

use super::{common, relation_tool};
use crate::steps::drawing::frame_probe::colors_at;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared::active_sketch_index;
use crate::steps::sketch::{assertions, relation_checks, trace};
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

type Place = [f64; 2];

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// The time for one Undo, and the largest number of steps to the last change of the sketch.
const UNDO_TIME: Duration = Duration::from_millis(1500);
const UNDO_STEPS: usize = 2;
/// The end of the name of each mark in the view.
const MARK: &str = " constraint";
/// The scenario state has the marks and the relations after the last Undo under this name.
const UNDONE: &str = "relations_after_undo";
/// The scenario state has the last relation of a step, and the number of its kind, under this name.
const LAST_MADE: &str = "last_relation";
/// Two ends of a straight line along the screen differ by less than this, in pixels.
const ALONG_PIXELS: i16 = 1;
/// Two ends of an oblique line differ by more than this, in pixels.
const OBLIQUE_PIXELS: i16 = 12;
/// From the center of the ellipse of the fixtures to a free place, in centimeters.
const BESIDE_ELLIPSE: Place = [-1.5, 2.0];
/// A curve is brighter than the background and the grid.
const INK: u8 = 130;
/// The largest difference of the channels of a gray color.
const GRAY_SPREAD: u8 = 50;

/// How the view shows a straight line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slope {
    Level,
    Upright,
    Oblique,
}

/// The part of the wire kinds that belongs to the command `tool`.
fn wire_part(tool: &str) -> String {
    match tool {
        "Symmetric" => "symmetr".into(),
        other => other.to_lowercase(),
    }
}

/// The wire kinds of all relations of the open sketch.
fn kinds(world: &BddWorld) -> Vec<String> {
    let rows = assertions::sketch_constraints(world, active_sketch_index(world));
    rows.into_iter().map(|row| row.kind).collect()
}

/// The view shows at least one mark of the relation `tool`, or it shows none.
///
/// # Example
/// `relation_flow::mark_is_there(world, "Fix", true)`
pub(super) fn mark_is_there(world: &BddWorld, tool: &str, there: bool) {
    let found = || marks(world).iter().any(|name| is_mark(name, tool));
    let settled = wait_for(SETTLE_TIME, || (found() == there).then_some(()));
    assert!(
        settled.is_some(),
        "marks: expected one of {tool:?} = {there}, got {:?}",
        marks(world)
    );
}

/// How many relations of `tool` the sketch has now. A fixed line has the kind "ground".
fn count_of(kinds: &[String], tool: &str) -> usize {
    let part = wire_part(tool);
    let is_same = |kind: &&String| {
        let kind = kind.to_lowercase();
        kind.contains(&part) || (part == "fix" && kind == "ground")
    };
    kinds.iter().filter(is_same).count()
}

/// The sketch gets exactly `count` relations of the command `tool`.
///
/// # Example
/// `relation_flow::has(world, "Symmetric", 1)`
pub(super) fn has(world: &BddWorld, tool: &str, count: usize) {
    let found = || count_of(&kinds(world), tool);
    let settled = wait_for(SETTLE_TIME, || (found() == count).then_some(()));
    assert!(
        settled.is_some(),
        "relations: expected {count} of {tool:?}, got {:?}",
        kinds(world)
    );
}

/// The sketch has exactly one relation of all the commands `tools`.
///
/// # Example
/// `relation_flow::has_only_one_of(world, &["Concentric", "Collinear"])`
pub(super) fn has_only_one_of(world: &BddWorld, tools: &[&str]) {
    let count = || -> usize {
        let kinds = kinds(world);
        tools.iter().map(|tool| count_of(&kinds, tool)).sum()
    };
    let settled = wait_for(SETTLE_TIME, || (count() == 1).then_some(()));
    let found = || kinds(world);
    assert!(settled.is_some(), "expected 1 of {tools:?}: {:?}", found());
}

/// Start the command `tool`, click each of `targets`, and see one more relation. The command
/// stays active.
///
/// # Example
/// `relation_flow::relate(world, "Equal", &[first, second])`
pub(super) fn relate(world: &mut BddWorld, tool: &str, targets: &[Target]) {
    let count = count_of(&kinds(world), tool);
    relation_tool::select(world, tool, targets);
    has(world, tool, count + 1);
    note_made(world, tool, count + 1);
}

/// Remember for [`last_relation_remains`] that the sketch has `count` relations of `tool`.
///
/// # Example
/// `relation_flow::note_made(world, "Equal", 1)`
pub(super) fn note_made(world: &mut BddWorld, tool: &str, count: usize) {
    let made = serde_json::to_string(&(tool, count)).expect("a relation as JSON");
    world.sketch.kv.insert(LAST_MADE.into(), made);
}

/// The command is over, and the relation of the last [`relate`] is still in the changed sketch.
///
/// # Example
/// `relation_flow::last_relation_remains(world)`
pub(super) fn last_relation_remains(world: &BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_changed(world);
    let made = world.sketch.kv.get(LAST_MADE);
    let made = made.expect("relations: expected an earlier step that makes a relation");
    let (tool, count): (String, usize) = serde_json::from_str(made).expect("a relation as JSON");
    has(world, &tool, count);
}

/// The sketch still has the last relation of [`relate`], or one relation of `tool` when the steps made
/// their relation in a different way.
///
/// # Example
/// `relation_flow::last_or(world, "Parallel")`
pub(super) fn last_or(world: &BddWorld, tool: &str) {
    match world.sketch.kv.contains_key(LAST_MADE) {
        true => last_relation_remains(world),
        false => has(world, tool, 1),
    }
}

/// As [`relate`], and end the command. The new state is the start for the next checks.
///
/// # Example
/// `relation_flow::relate_and_leave(world, "Fix", &[line])`
pub(super) fn relate_and_leave(world: &mut BddWorld, tool: &str, targets: &[Target]) {
    relate(world, tool, targets);
    round_tool::leave(world);
}

/// Give each line of `numbers` its own relation in one use of the command `tool`.
///
/// # Example
/// `relation_flow::relate_each_line(world, "Vertical", &[0, 1])`
pub(super) fn relate_each_line(world: &mut BddWorld, tool: &str, numbers: &[usize]) {
    let count = count_of(&kinds(world), tool);
    relation_tool::open(world, tool);
    for (done, number) in (1..).zip(numbers) {
        relation_tool::asks_first(world);
        let line = line_tool::curve(world, *number);
        pick::click(world, line);
        has(world, tool, count + done);
    }
}

/// The view shows the line `number` with this slope.
///
/// # Example
/// `relation_flow::line_is(world, 0, Slope::Level)`
pub(super) fn line_is(world: &BddWorld, number: usize, slope: Slope) {
    let ends = || pick::pixels_at(world, &line_tool::ends(world, number));
    let shown = || slope_of([ends()[0], ends()[1]]);
    let settled = wait_for(SETTLE_TIME, || (shown() == Some(slope)).then_some(()));
    assert!(
        settled.is_some(),
        "line {number}: expected {slope:?} in the view, got the ends {:?} (pixels)",
        ends()
    );
}

fn slope_of([from, to]: [[i16; 2]; 2]) -> Option<Slope> {
    let [across, up] = [0, 1].map(|axis| (to[axis] - from[axis]).abs());
    match (across, up) {
        (_, up) if up <= ALONG_PIXELS && across > OBLIQUE_PIXELS => Some(Slope::Level),
        (across, _) if across <= ALONG_PIXELS && up > OBLIQUE_PIXELS => Some(Slope::Upright),
        _ if across > OBLIQUE_PIXELS && up > OBLIQUE_PIXELS => Some(Slope::Oblique),
        _ => None,
    }
}

/// The line `number` was oblique after the last Undo.
///
/// # Example
/// `relation_flow::line_was_oblique(world, 1)`
pub(super) fn line_was_oblique(world: &BddWorld, number: usize) {
    let before = trace::before(world).into_iter();
    let line = before.filter(|shape| shape.kind == "line").nth(number);
    let line = line.unwrap_or_else(|| panic!("line {number}: expected it after Undo"));
    let pixels = pick::pixels_at(world, &line.points);
    let slope = slope_of([pixels[0], pixels[1]]);
    assert_eq!(slope, Some(Slope::Oblique), "line {number} after Undo");
}

/// The view shows `count` marks of the relation `tool`.
///
/// # Example
/// `relation_flow::marks_are(world, "Equal", 2)`
pub(super) fn marks_are(world: &BddWorld, tool: &str, count: usize) {
    let found = || {
        marks(world)
            .iter()
            .filter(|name| is_mark(name, tool))
            .count()
    };
    let settled = wait_for(SETTLE_TIME, || (found() == count).then_some(()));
    assert!(
        settled.is_some(),
        "marks: expected {count} of {tool:?}, got {:?}",
        marks(world)
    );
}

fn is_mark(name: &str, tool: &str) -> bool {
    name.strip_suffix(MARK) == Some(tool)
}

fn marks(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().unwrap_or_default().into_iter();
    let names = nodes
        .filter(|node| node.role == "button")
        .map(|node| node.name);
    names.filter(|name| name.ends_with(MARK)).collect()
}

/// Exactly `count` marks of the relation `tool` have the state of a selected object.
///
/// # Example
/// `relation_flow::selected_marks_are(world, "Symmetric", 3)`
pub(super) fn selected_marks_are(world: &BddWorld, tool: &str, count: usize) {
    let found = || {
        let nodes = world.query_widgets().unwrap_or_default().into_iter();
        let chosen = nodes.filter(|node| is_mark(&node.name, tool) && node.checked);
        chosen.count()
    };
    let settled = wait_for(SETTLE_TIME, || (found() == count).then_some(()));
    assert!(
        settled.is_some(),
        "marks of {tool:?}: expected {count} selected, got {}",
        found()
    );
}

/// Show all marks, and right-click the mark of `tool` that is nearest to the line `number`.
///
/// # Example
/// `relation_flow::open_mark_menu_at_line(world, "Vertical", 1)`
pub(super) fn open_mark_menu_at_line(world: &mut BddWorld, tool: &str, number: usize) {
    pick::look_beside_menu(world, line_tool::ends(world, number));
    right_click_mark_at_line(world, tool, number);
}

/// As [`open_mark_menu_at_line`], in the present view.
///
/// # Example
/// `relation_flow::right_click_mark_at_line(world, "Symmetric", 1)`
pub(super) fn right_click_mark_at_line(world: &mut BddWorld, tool: &str, number: usize) {
    common::tap_key_step(world, "F8");
    let near = line_tool::middle(world, number);
    pick::right_click_glyph_near(world, &format!("{tool}{MARK}"), near);
    expect::menu_open(world, true);
}

/// The lines `numbers` have the color of the selection. The check looks at a place that the open
/// menu does not cover.
///
/// # Example
/// `relation_flow::lines_are_selected(world, &[0, 1])`
pub(super) fn lines_are_selected(world: &mut BddWorld, numbers: &[usize]) {
    for number in numbers {
        let place = relation_tool::beside_mark_of(world, *number);
        pick::target_has_selection_color(world, place, true);
    }
}

/// Take the last edit back, note what the sketch and the view have then, and do the edit again.
///
/// # Example
/// `relation_flow::undo_then_redo(world)`
pub(super) fn undo_then_redo(world: &mut BddWorld) {
    let state = |world: &BddWorld| (kinds(world), trace::shapes(world));
    let before = state(world);
    let steps = undo_to_a_change(world, &before);
    let kept = serde_json::to_string(&kinds(world)).expect("relations as JSON");
    world.sketch.kv.insert(UNDONE.into(), kept);
    for _ in 0..steps {
        common::redo_step(world);
    }
    let redone = wait_for(SETTLE_TIME, || (state(world).0 == before.0).then_some(()));
    redone.unwrap_or_else(|| panic!("Redo: expected the relations {:?}", before.0));
}

/// Undo until the relations or the curves change, and give the number of the steps. F8 is also an
/// edit of the document, thus an earlier look at the marks can take one step.
fn undo_to_a_change(world: &mut BddWorld, before: &(Vec<String>, Vec<trace::Shape>)) -> usize {
    for step in 1..=UNDO_STEPS {
        common::undo_step(world);
        let changed = || (kinds(world), trace::shapes(world)) != *before;
        if wait_for(UNDO_TIME, || changed().then_some(())).is_some() {
            return step;
        }
    }
    panic!("Undo: expected a change of {before:?} in {UNDO_STEPS} steps");
}

/// The sketch had `undone` relations of `tool` after the last Undo, and it has `redone` now.
///
/// # Example
/// `relation_flow::came_in_turn(world, "Vertical", [2, 1])`
pub(super) fn came_in_turn(world: &BddWorld, tool: &str, [undone, redone]: [usize; 2]) {
    let kept = world.sketch.kv.get(UNDONE);
    let kept = kept.expect("relations: expected an earlier step with Undo and Redo");
    let kept: Vec<String> = serde_json::from_str(kept).expect("relations as JSON");
    assert_eq!(
        count_of(&kept, tool),
        undone,
        "{tool:?} after Undo: {kept:?}"
    );
    has(world, tool, redone);
}

/// The outline of the first ellipse goes through the place `reach` from its center, or it does not.
/// The contract gives only the center, thus the check looks at the view.
///
/// # Example
/// `relation_flow::ellipse_reaches(world, [1.0, 0.0], true)`
pub(super) fn ellipse_reaches(world: &mut BddWorld, reach: Place, there: bool) {
    // The active command shows its mark beside the pointer, thus the pointer goes far away.
    let [x, y] = relation_tool::center_of(world, "ellipse");
    pick::hover(
        world,
        Target::At([x + BESIDE_ELLIPSE[0], y + BESIDE_ELLIPSE[1]]),
    );
    for sign in [1.0, -1.0] {
        let [x, y] = relation_tool::center_of(world, "ellipse");
        let at = [x + reach[0] * sign, y + reach[1] * sign];
        let seen = wait_for(SETTLE_TIME, || (has_ink(world, at) == there).then_some(()));
        assert!(
            seen.is_some(),
            "ellipse: expected its outline at {at:?} (cm) = {there}, got the colors {:?}",
            colors_near(world, at)
        );
    }
}

/// True when the view shows a curve at `at`, in centimeters.
///
/// # Example
/// `relation_flow::has_ink(world, [0.0, 0.0])`
pub(super) fn has_ink(world: &mut BddWorld, at: Place) -> bool {
    let seen = colors_near(world, at);
    seen.iter()
        .any(|color| color.iter().any(|part| *part > INK))
}

/// True when the view shows a colored curve at `at`, in centimeters. The lines of the grid are gray.
///
/// # Example
/// `relation_flow::has_colored_ink(world, [0.0, 0.0])`
pub(super) fn has_colored_ink(world: &mut BddWorld, at: Place) -> bool {
    colors_near(world, at).into_iter().any(is_colored)
}

/// The channels of a gray line and of the background are nearly equal.
fn is_colored(color: [u8; 3]) -> bool {
    let [low, high] = [color.iter().min(), color.iter().max()];
    let spread = high.zip(low).map(|(high, low)| high - low);
    spread.is_some_and(|spread| spread > GRAY_SPREAD)
}

fn colors_near(world: &mut BddWorld, at: Place) -> Vec<[u8; 3]> {
    let [x, y] = pick::pixel_at(world, at);
    colors_at(world, [x - 2, y - 2, 5, 5])
}

/// The view shows the major axis of the first ellipse as a line with gaps. `reach` goes from the
/// center to an end of this axis.
///
/// # Example
/// `relation_flow::has_dashed_axis(world, [0.8, 0.6])`
pub(super) fn has_dashed_axis(world: &mut BddWorld, reach: Place) {
    let [x, y] = relation_tool::center_of(world, "ellipse");
    let parts = (-16..=16).map(|step| f64::from(step) * 0.05);
    // The center has its own mark, and the outline crosses the ends.
    let parts: Vec<f64> = parts.filter(|part| part.abs() > 0.12).collect();
    let inked = |part: &&f64| has_ink(world, [x + reach[0] * **part, y + reach[1] * **part]);
    let count = parts.iter().filter(inked).count();
    assert!(
        count > 2 && count < parts.len(),
        "ellipse: expected a dashed axis, got ink at {count} of {} places",
        parts.len()
    );
}

/// Do the refused selection again and see the question again: no answer changed its frequency.
///
/// # Example
/// `relation_flow::is_asked_again(world, "Vertical", &[line])`
pub(super) fn is_asked_again(world: &mut BddWorld, tool: &str, targets: &[Target]) {
    let count = kinds(world).len();
    relation_tool::select(world, tool, targets);
    expect::text_shown(
        world,
        &["Create Constraint", "Sketch constraint already exists"],
    );
    relation_tool::cancel_question(world);
    round_tool::leave(world);
    assert_eq!(kinds(world).len(), count, "relations after a refused one");
}

/// The command `tool` is over, and the sketch has its first geometry with `count` relations.
///
/// # Example
/// `relation_flow::ended_unchanged(world, "Vertical", 2)`
pub(super) fn ended_unchanged(world: &BddWorld, tool: &str, count: usize) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
    has(world, tool, count);
    relation_checks::has_no_redundant_relation(world);
}

#[cfg(test)]
mod tests {
    use super::{Slope, count_of, is_colored, is_mark, slope_of};

    #[test]
    fn a_gray_grid_line_is_not_a_colored_curve() {
        assert!(!is_colored([150, 155, 170]));
        assert!(is_colored([140, 130, 230]));
    }

    #[test]
    fn a_slope_needs_a_clear_direction() {
        let at = |to| slope_of([[10, 10], to]);
        assert_eq!(at([90, 11]), Some(Slope::Level));
        assert_eq!(at([10, 90]), Some(Slope::Upright));
        assert_eq!(at([90, 60]), Some(Slope::Oblique));
        assert_eq!(at([90, 15]), None);
    }

    #[test]
    fn a_fixed_line_counts_as_a_fix_relation() {
        let kinds = ["ground", "equalRadius", "symmetry"].map(String::from);
        assert_eq!(count_of(&kinds, "Fix"), 1);
        assert_eq!(count_of(&kinds, "Equal"), 1);
        assert_eq!(count_of(&kinds, "Symmetric"), 1);
    }

    #[test]
    fn a_mark_has_the_full_name_of_its_relation() {
        assert!(is_mark("Vertical constraint", "Vertical"));
        assert!(!is_mark("Vertical", "Vertical"));
    }
}
