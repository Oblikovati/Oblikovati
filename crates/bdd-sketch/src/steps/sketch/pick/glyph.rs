// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input on visible 2D sketch constraint glyphs (#4401).

use super::{Side, Target, locate, look_beside_its_menu, screen_sketch};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_bdd_core::steps::sketch::pick::menu_room::{MenuRows, is_in_view};
use std::time::Duration;

const GLYPH_TIME: Duration = Duration::from_secs(2);
const LAST_GLYPH: &str = "last_glyph_pos";
const FORMER_LOWER_GLYPH: &str = "former_lower_glyph_pos";
const PARALLEL: &str = "Parallel constraint";

/// Click a visible constraint glyph, optionally preferring the one nearest `side`.
///
/// # Example
/// `pick::click_glyph(world, "Parallel constraint", Some(Side::Top))`
pub(in crate::steps::sketch) fn click_glyph(world: &mut BddWorld, label: &str, side: Option<Side>) {
    let pos = find_glyph(world, label, side);
    save_pos(world, LAST_GLYPH, pos);
    world.click_at(pos).expect("click constraint glyph");
}

/// Right-click a visible constraint glyph, optionally preferring the one nearest `side`.
///
/// # Example
/// `pick::right_click_glyph(world, "Parallel constraint", Some(Side::Top))`
pub(in crate::steps::sketch) fn right_click_glyph(
    world: &mut BddWorld,
    label: &str,
    side: Option<Side>,
) {
    let pos = find_glyph(world, label, side);
    save_pos(world, LAST_GLYPH, pos);
    world
        .right_click_at(pos)
        .expect("right-click constraint glyph");
}

/// Right-click a glyph `label` in a view that shows a part of each curve beside the menu. A relation
/// has a glyph at each of its curves, and the menu of a low one covers less.
///
/// # Example
/// `pick::right_click_clearest_glyph(world, "Parallel constraint")`
pub(in crate::steps::sketch) fn right_click_clearest_glyph(world: &mut BddWorld, label: &str) {
    look_beside_its_menu(world, |world| {
        let clearest = clearest_glyph(world, label);
        clearest.map_or(usize::MAX, |(hidden, _)| hidden)
    });
    let clearest = wait_for(GLYPH_TIME, || clearest_glyph(world, label));
    let clearest = clearest.unwrap_or_else(|| panic!("glyph {label:?}: expected in the view"));
    save_pos(world, LAST_GLYPH, clearest.1);
    let clicked = world.right_click_at(clearest.1);
    clicked.expect("right-click the clearest glyph");
}

/// The glyph `label` in the view whose menu hides the fewest complete curves, after their number.
fn clearest_glyph(world: &BddWorld, label: &str) -> Option<(usize, [i16; 2])> {
    let (shapes, view) = screen_sketch(world);
    let menu = (view.window(), MenuRows::OfMark);
    let nodes = world.query_widgets().ok()?.into_iter();
    let same = nodes.filter(|node| node.role == "button" && node.name == label);
    let places = same.filter_map(|node| node.center());
    let seen = places.filter(|at| is_in_view(menu.0, at.map(f64::from)));
    let hidden = |at: [i16; 2]| shapes.hidden_by_menu(menu, at.map(f64::from)).0;
    seen.map(|at| (hidden(at), at)).min()
}

/// Right-click the visible glyph `label` that is nearest to `near`.
///
/// # Example
/// `pick::right_click_glyph_near(world, "Vertical constraint", line_tool::middle(world, 1))`
pub(in crate::steps::sketch) fn right_click_glyph_near(
    world: &mut BddWorld,
    label: &str,
    near: Target,
) {
    let anchor = locate(world, near);
    let pos = wait_for(GLYPH_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let same = |node: &&A11yNode| node.role == "button" && node.name == label;
        nearest_center(nodes.iter().filter(same), Some(anchor))
    });
    let pos = pos.unwrap_or_else(|| panic!("glyph {label:?} near {near:?}: expected on screen"));
    save_pos(world, LAST_GLYPH, pos);
    world.right_click_at(pos).expect("right-click the glyph");
}

/// Click the last clicked constraint glyph again, or the top Parallel glyph if none was recorded.
///
/// # Example
/// `pick::click_same_glyph(world)`
pub(in crate::steps::sketch) fn click_same_glyph(world: &mut BddWorld) {
    if let Some(pos) = load_pos(world, LAST_GLYPH) {
        world.click_at(pos).expect("click same constraint glyph");
        return;
    }
    click_glyph(world, PARALLEL, Some(Side::Top));
}

/// Right-click a constraint glyph and choose `Hide` from its marking menu.
///
/// # Example
/// `pick::hide_glyph(world, "Parallel constraint", Side::Top)`
pub(in crate::steps::sketch) fn hide_glyph(world: &mut BddWorld, label: &str, side: Side) {
    if let Some(lower) = try_find_glyph(world, label, Some(Side::Bottom)) {
        save_pos(world, FORMER_LOWER_GLYPH, lower);
    }
    right_click_glyph(world, label, Some(side));
    expect::text_shown(world, &["Hide"]);
    world.click_widget("Hide").expect("click Hide in menu");
}

/// Click the previously recorded screen position of the lower parallel glyph after it was hidden.
///
/// # Example
/// `pick::click_former_lower_glyph(world)`
pub(in crate::steps::sketch) fn click_former_lower_glyph(world: &mut BddWorld) {
    let pos = load_pos(world, FORMER_LOWER_GLYPH)
        .unwrap_or_else(|| locate(world, Target::Edge(Side::Bottom)));
    world.click_at(pos).expect("click former lower glyph");
}

/// Click the other horizontal-side Parallel glyph (opposite of the last clicked one).
///
/// # Example
/// `pick::click_other_horizontal_glyph(world)`
pub(in crate::steps::sketch) fn click_other_horizontal_glyph(world: &mut BddWorld) {
    let other = match load_pos(world, LAST_GLYPH) {
        Some(prev) => {
            let top = locate(world, Target::Edge(Side::Top));
            let bottom = locate(world, Target::Edge(Side::Bottom));
            if dist_sq(prev, top) <= dist_sq(prev, bottom) {
                Side::Bottom
            } else {
                Side::Top
            }
        }
        None => Side::Top,
    };
    click_glyph(world, PARALLEL, Some(other));
}

/// Click the remaining non-Parallel constraint glyph nearest the top edge.
///
/// # Example
/// `pick::click_other_top_glyph(world)`
pub(in crate::steps::sketch) fn click_other_top_glyph(world: &mut BddWorld) {
    let target = locate(world, Target::Edge(Side::Top));
    let pos = wait_for(GLYPH_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let candidates = nodes.iter().filter(|n| {
            n.role == "button" && n.name.ends_with(" constraint") && n.name != PARALLEL
        });
        nearest_center(candidates, Some(target))
    });
    let pos = pos.expect("remaining non-Parallel constraint glyph near top edge");
    save_pos(world, LAST_GLYPH, pos);
    world.click_at(pos).expect("click remaining top glyph");
}

fn find_glyph(world: &BddWorld, label: &str, side: Option<Side>) -> [i16; 2] {
    try_find_glyph(world, label, side)
        .unwrap_or_else(|| panic!("constraint glyph {label:?} ({side:?}): expected on screen"))
}

fn try_find_glyph(world: &BddWorld, label: &str, side: Option<Side>) -> Option<[i16; 2]> {
    let anchor = side.map(|s| locate(world, Target::Edge(s)));
    wait_for(GLYPH_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let matching = nodes
            .iter()
            .filter(|n| n.role == "button" && n.name == label);
        nearest_center(matching, anchor)
    })
}

fn nearest_center<'a>(
    nodes: impl Iterator<Item = &'a A11yNode>,
    anchor: Option<[i16; 2]>,
) -> Option<[i16; 2]> {
    let mut centers = nodes.filter_map(A11yNode::center);
    match anchor {
        Some(target) => centers.min_by_key(|pos| dist_sq(*pos, target)),
        None => centers.next(),
    }
}

fn dist_sq(a: [i16; 2], b: [i16; 2]) -> i64 {
    let dx = i64::from(a[0]) - i64::from(b[0]);
    let dy = i64::from(a[1]) - i64::from(b[1]);
    dx * dx + dy * dy
}

fn save_pos(world: &mut BddWorld, key: &str, pos: [i16; 2]) {
    world
        .sketch
        .kv
        .insert(key.into(), format!("{},{}", pos[0], pos[1]));
}

fn load_pos(world: &BddWorld, key: &str) -> Option<[i16; 2]> {
    let raw = world.sketch.kv.get(key)?;
    let (x, y) = raw.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}
