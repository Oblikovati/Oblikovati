// SPDX-License-Identifier: GPL-2.0-only
//! The marks of the relations beside the edges of a rectangle, as the window shows them (#4430).

use super::common;
use crate::a11y::A11yNode;
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::view_colors::{self, Color};
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub(super) const PARALLEL: &str = "Parallel constraint";
const SIDES: [Side; 4] = [Side::Top, Side::Bottom, Side::Left, Side::Right];
const SETTLE_TIME: Duration = Duration::from_secs(3);
/// The background of a selected mark.
const SELECTED: Color = [217, 41, 41];

fn distance_sq(a: [i16; 2], b: [i16; 2]) -> i64 {
    let axis = |index: usize| i64::from(a[index]) - i64::from(b[index]);
    axis(0).pow(2) + axis(1).pow(2)
}

/// The marks whose name ends with `name` and that are nearer to `side` than to the other edges.
fn marks_beside(world: &BddWorld, name: &str, side: Side) -> Vec<A11yNode> {
    let edges = SIDES.map(|side| pick::locate(world, Target::Edge(side)));
    let wanted = pick::locate(world, Target::Edge(side));
    let is_beside = |node: &A11yNode| {
        let at = node.center()?;
        let nearest = edges.into_iter().min_by_key(|edge| distance_sq(*edge, at));
        (nearest == Some(wanted)).then_some(())
    };
    let nodes = world.query_widgets().unwrap_or_default().into_iter();
    let marks = nodes.filter(|node| node.role == "button" && node.name.ends_with(name));
    marks.filter(|node| is_beside(node).is_some()).collect()
}

/// Each of `sides` has a mark `name` in the view, or none of them has one.
///
/// # Example
/// `glyph_marks::are_beside(world, glyph_marks::PARALLEL, &[Side::Top], true)`
pub(super) fn are_beside(world: &BddWorld, name: &str, sides: &[Side], shown: bool) {
    let is_right = |side: &Side| marks_beside(world, name, *side).is_empty() != shown;
    let settled = wait_for(SETTLE_TIME, || sides.iter().all(is_right).then_some(()));
    let wrong = sides.iter().filter(|side| !is_right(side));
    assert!(
        settled.is_some(),
        "marks {name:?}: expected shown = {shown} beside each edge, but not so beside {:?}",
        wrong.collect::<Vec<_>>()
    );
}

/// The marks `name` beside `sides` are red as selected marks, or they have the usual color.
///
/// # Example
/// `glyph_marks::are_red(world, glyph_marks::PARALLEL, &[Side::Top, Side::Bottom], true)`
pub(super) fn are_red(world: &mut BddWorld, name: &str, sides: &[Side], red: bool) {
    are_beside(world, name, sides, true);
    for side in sides {
        let settled = wait_for(SETTLE_TIME, || {
            let marks = marks_beside(world, name, *side);
            let same = marks.iter().all(|mark| mark.checked == red);
            marks.first().filter(|_| same)?.bounds
        });
        let place = settled.unwrap_or_else(|| panic!("mark at {side:?}: expected red = {red}"));
        view_colors::area_shows(world, place, SELECTED, red);
    }
}

/// These edges of the rectangle have the color of the selection, or they have the usual color.
///
/// # Example
/// `glyph_marks::edges_are_blue(world, &[Side::Top], true)`
pub(super) fn edges_are_blue(world: &mut BddWorld, sides: &[Side], blue: bool) {
    for side in sides {
        pick::target_has_selection_color(world, Target::Edge(*side), blue);
    }
}

/// Click the Parallel mark beside `side`.
///
/// # Example
/// `glyph_marks::click_parallel(world, Side::Top)`
pub(super) fn click_parallel(world: &mut BddWorld, side: Side) {
    are_beside(world, PARALLEL, &[side], true);
    pick::click_glyph(world, PARALLEL, Some(side));
}

/// Right-click an empty place, and see the menu.
///
/// # Example
/// `glyph_marks::open_menu(world)`
pub(super) fn open_menu(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::menu_open(world, true);
}

/// Press F8, and see that the marks are on.
///
/// # Example
/// `glyph_marks::show_all(world)`
pub(super) fn show_all(world: &mut BddWorld) {
    common::tap_key_step(world, "F8");
    expect::constraint_glyphs(world, true);
}
