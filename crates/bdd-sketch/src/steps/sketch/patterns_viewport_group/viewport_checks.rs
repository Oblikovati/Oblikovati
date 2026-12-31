// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows as selected in the scenarios for the selection in the viewport (#4430). A
//! curve of the selection is in the color of the selection, and a selected mark is checked.

use super::ops;
use crate::steps::drawing::frame_probe::{capture_place, red_pixels};
use crate::steps::shell::live_controls;
use crate::steps::{
    expect,
    sketch::{
        pick::{self, Side, Target},
        shared_asserts::{active_sketch_entities, entity_points_cm},
        trace,
    },
};
use crate::world::BddWorld;
use oblikovati_bdd_core::steps::sketch::menu_covers;

pub(super) const PARALLEL: &str = "Parallel constraint";
pub(super) const HORIZONTAL: &str = "Horizontal constraint";
pub(super) const LEVEL: [Side; 2] = [Side::Top, Side::Bottom];
pub(super) const UPRIGHT: [Side; 2] = [Side::Left, Side::Right];

/// # Example
/// `view::selected(world, Target::Arc)`
pub(super) fn selected(world: &mut BddWorld, target: Target) {
    pick::target_has_selection_color(world, target, true);
}

/// # Example
/// `view::free(world, Target::Arc)`
pub(super) fn free(world: &mut BddWorld, target: Target) {
    pick::target_has_selection_color(world, target, false);
}

/// # Example
/// `view::sides(world, view::LEVEL, true)`
pub(super) fn sides(world: &mut BddWorld, sides: [Side; 2], chosen: bool) {
    for side in sides {
        pick::target_has_selection_color(world, Target::Edge(side), chosen);
    }
}

/// No side of the rectangle has the color of the selection.
pub(super) fn rectangle_is_free(world: &mut BddWorld) {
    sides(world, LEVEL, false);
    sides(world, UPRIGHT, false);
}

/// The relation of two sides is selected: its marks are checked and its two sides are blue.
pub(super) fn relation_of(world: &mut BddWorld, related: [Side; 2]) {
    expect::selected(world, 1);
    marks_are(world, PARALLEL, true);
    sides(world, related, true);
}

/// One pair of sides that the relation can join is blue, and the other two sides are not.
pub(super) fn one_pair_is_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    let is_level = side_is_blue(world, Side::Top);
    let [related, other] = if is_level {
        [LEVEL, UPRIGHT]
    } else {
        [UPRIGHT, LEVEL]
    };
    sides(world, related, true);
    sides(world, other, false);
}

fn side_is_blue(world: &mut BddWorld, side: Side) -> bool {
    let places = pick::places_on(world, Target::Edge(side)).into_iter();
    let free = places.into_iter().find(|at| !menu_covers(world, *at));
    let at = free.unwrap_or_else(|| panic!("side {side:?}: expected a part that no menu covers"));
    pick::hover(world, Target::Empty);
    pick::pixel_is_selected(world, at)
}

/// Each checked mark `label` that no menu covers has red pixels, and there is one or more of them.
pub(super) fn checked_marks_are_red(world: &mut BddWorld, label: &str) {
    marks_are(world, label, true);
    let nodes = live_controls::nodes(world).into_iter();
    let marks = nodes.filter(|node| node.name == label && node.checked);
    let areas: Vec<_> = marks.filter_map(|mark| mark.bounds).collect();
    let is_free = |[x, y, w, h]: &[i16; 4]| !menu_covers(world, [x + w / 2, y + h / 2]);
    let free: Vec<_> = areas.iter().copied().filter(is_free).collect();
    assert!(
        !free.is_empty(),
        "{label}: menus cover the marks at {areas:?}"
    );
    for place in free {
        let (picture, area) = capture_place(world, place);
        assert!(
            red_pixels(&picture, area) > 0,
            "{label} at {place:?}: expected red"
        );
    }
}

/// With `chosen`, exactly the marks of one relation of the name `label` are checked: one mark at
/// each of its curves. Without it, no such mark is checked.
pub(super) fn marks_are(world: &mut BddWorld, label: &str, chosen: bool) {
    live_controls::eventually("marks of the relations", || {
        let nodes = live_controls::nodes(world);
        let marks: Vec<_> = nodes.iter().filter(|node| node.name == label).collect();
        let checked = marks.iter().filter(|node| node.checked).count();
        let is_right = !marks.is_empty() && (checked > 0) == chosen;
        let message = || format!("{label}: expected checked = {chosen}, got {marks:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

/// The cue beside the last click names a mark, such as a dimension.
pub(super) fn cue_names(world: &mut BddWorld, kind: &str) {
    let wanted = format!(". {kind}");
    live_controls::eventually("cue at the click", || {
        let nodes = live_controls::nodes(world);
        let mut names = nodes.iter().map(|node| node.name.as_str());
        let message = || format!("expected a candidate {kind:?} in the view");
        names
            .any(|name| name.ends_with(&wanted))
            .then_some(())
            .ok_or_else(message)
    });
}

/// The seeded ellipse has the color of the selection on its curve, or it has a different one.
pub(super) fn ellipse_is(world: &mut BddWorld, chosen: bool) {
    // Places away from the ends of the two axes of 20 mm and 10 mm; the first one that no menu covers.
    let (_, view) = pick::screen_sketch(world);
    let places = [2.2_f64, 1.4, 1.2, 0.9, 1.8, 1.5, 1.6, 3.5, 5.5].map(|turn| {
        let (sine, cosine) = turn.sin_cos();
        pick::rounded(
            view.pixel([2.0 * cosine, sine])
                .expect("ellipse in the view"),
        )
    });
    let mut places = places.into_iter();
    let top = places.clone().min_by_key(|at| at[1]);
    let free = places.find(|at| !menu_covers(world, *at));
    // The menu of the mark leaves only some pixels of the top free. No menu has the color of the
    // selection, thus this place can prove a selected ellipse, but not a free one.
    let at = free.or(top.filter(|_| chosen));
    let at = at.expect("ellipse: expected a part that no menu covers");
    pick::hover(world, Target::Empty);
    pick::pixel_has_selection_color(world, at, chosen);
}

/// The list has this number of curves after its other candidates.
pub(super) fn list_at_junction(world: &mut BddWorld, curves: usize) {
    pick::chooser_lists(world, &["Point", "Constraint", "Curve"]);
    let found = ["Point", "Constraint", "Curve"].map(|kind| pick::candidate_count(world, kind));
    assert_eq!(found, [1, 1, curves], "points, constraints, and curves");
}

/// Show or hide all marks with the key that the user has for it.
pub(super) fn show_marks(world: &mut BddWorld, shown: bool) {
    ops::ensure_active_sketch(world);
    ops::tap_key(world, if shown { "F8" } else { "F9" });
    expect::constraint_glyphs(world, shown);
}

/// Click `target`, and see that it is the only selected item.
pub(super) fn select(world: &mut BddWorld, target: Target) {
    ops::ensure_active_sketch(world);
    pick::look_at_sketch(world);
    trace::note_start(world);
    pick::click(world, target);
    expect::selected(world, 1);
}

/// Click the junction, and choose the first candidate of `kind` in the list.
pub(super) fn choose_at_junction(world: &mut BddWorld, kind: &str) {
    open_junction_list(world);
    pick::choose_candidate(world, kind, 0);
    expect::selected(world, 1);
}

/// Choose the candidate of the curve `target` in the open list. The rows of two curves have the same
/// text, thus the user tries them until the curve has the color of the selection.
pub(super) fn choose_curve(world: &mut BddWorld, target: Target) {
    let count = pick::candidate_count(world, "Curve");
    for nth in 0..count {
        if nth > 0 {
            pick::chooser_open(world);
        }
        pick::choose_candidate(world, "Curve", nth);
        pick::hover(world, Target::Empty);
        let place = pick::locate(world, target);
        if pick::pixel_is_selected(world, place) {
            return;
        }
    }
    panic!("{target:?}: expected one of the {count} curves of the list to select it");
}

/// One of the two lines of the junction has the color of the selection, and the other one has not.
pub(super) fn one_junction_line(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::hover(world, Target::Empty);
    let ends = [Target::Edge(Side::Top), Target::Line];
    let chosen = ends.map(|line| {
        let place = pick::locate(world, line);
        pick::pixel_is_selected(world, place)
    });
    assert_ne!(
        chosen[0], chosen[1],
        "[rectangle edge, branch line]: {chosen:?}"
    );
}

/// Click the junction, and open the list of its candidates.
pub(super) fn open_junction_list(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    pick::look_at_sketch(world);
    pick::click(world, Target::Junction);
    pick::chooser_open(world);
}

/// The view shows `count` marks of Parallel. The rectangle has two such relations with two marks
/// each, thus two marks stay when the user hides one relation.
pub(super) fn parallel_marks_are(world: &mut BddWorld, count: usize) {
    live_controls::eventually("Parallel marks", || {
        let nodes = live_controls::nodes(world);
        let found = nodes.iter().filter(|node| node.name == PARALLEL).count();
        let message = || format!("expected {count} marks of {PARALLEL:?}, got {found}");
        (found == count).then_some(()).ok_or_else(message)
    });
}

/// Right-click `target` with the sketch in the upper part of the view, where the menu does not cover
/// all of it.
pub(super) fn right_click(world: &mut BddWorld, target: Target) {
    match target {
        Target::Empty => pick::look_far_above_menu(world),
        Target::Junction => look_beside_menu_of_junction(world),
        // A closer view does not show the text at the end of the leader.
        Target::RadiusLeader => pick::look_above_menu(world),
        _ => look_beside_its_menu(world, |world| pick::hidden_by_menu_on(world, target)),
    }
    pick::right_click(world, target);
}

/// The parts of the usual distance that a user tries until no complete curve is below the menu, and
/// the places of the sketch beside the middle of the view.
const DISTANCES: [f64; 5] = [1.0, 0.8, 0.65, 0.5, 0.4];
const BESIDE: [f64; 3] = [0.0, 0.35, -0.35];

fn closer_views() -> impl Iterator<Item = (f64, [f64; 2])> {
    let places = || BESIDE.iter().flat_map(|x| BESIDE.map(|y| [*x, y]));
    let views = DISTANCES.into_iter();
    views.flat_map(move |part| places().map(move |beside| (part, beside)))
}

/// Right-click the first mark `label` in a view that shows a part of each curve beside the menu.
pub(super) fn right_click_mark(world: &mut BddWorld, label: &str) {
    look_beside_its_menu(world, |world| pick::hidden_by_menu_of_glyph(world, label));
    pick::right_click_glyph(world, label, None);
}

/// Look so near that the second branch line, which starts at the junction, is wider than the menu.
fn look_beside_menu_of_junction(world: &BddWorld) {
    let (shapes, _) = pick::screen_sketch(world);
    let is_branch = |line| !shapes.is_rectangle_edge(line);
    let branch = shapes.lines.iter().rposition(is_branch);
    let rows = active_sketch_entities(world);
    let mut lines = rows.iter().filter(|row| row.kind == "line");
    let line = lines.nth(branch.expect("junction: expected a second branch line"));
    let ends = entity_points_cm(line.expect("sketch: expected the branch line"));
    pick::look_beside_menu(world, [ends[0], ends[1]]);
}

/// Look at the sketch so that `hidden`, the number of curves without a visible part, is zero.
fn look_beside_its_menu(world: &BddWorld, hidden: impl Fn(&BddWorld) -> usize) {
    pick::look_above_menu(world);
    let mut views = closer_views();
    while hidden(world) > 0 {
        let Some((part, beside)) = views.next() else {
            return pick::look_above_menu(world);
        };
        pick::look_at_curves_by(world, part, beside);
    }
}

/// Places on the second branch line of the junction. The second one is its middle.
fn second_branch(world: &BddWorld) -> [[i16; 2]; 6] {
    let (shapes, _) = pick::screen_sketch(world);
    let mut lines = shapes.lines.iter().rev();
    let branch = lines.find(|line| !shapes.is_rectangle_edge(line));
    let [from, to] = *branch.expect("junction: expected a second branch line");
    [0.15, 0.4, 0.7, 0.85, 0.93, 0.98]
        .map(|part| pick::rounded([0, 1].map(|axis| from[axis] + part * (to[axis] - from[axis]))))
}

/// Click the second branch line away from its ends.
pub(super) fn select_second_branch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    pick::look_at_sketch(world);
    let [_, middle, ..] = second_branch(world);
    world.click_at(middle).expect("click the second branch");
    expect::selected(world, 1);
}

/// The second branch line is in the color of the selection at a place that no menu covers, or in a
/// different color.
pub(super) fn second_branch_is(world: &mut BddWorld, chosen: bool) {
    let mut places = second_branch(world).into_iter();
    let free = places.find(|at| !menu_covers(world, *at));
    let at = free.expect("second branch: expected a part that no menu covers");
    pick::hover(world, Target::Empty);
    pick::pixel_has_selection_color(world, at, chosen);
}
